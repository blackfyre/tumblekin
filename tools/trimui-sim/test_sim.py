"""The tests of sim.py. They show nothing on the desktop: windows go to a hidden display of Xvfb.

Run them with: python3 tools/trimui-sim/test_sim.py
"""

import os
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
import tkinter
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
import sim  # noqa: E402

HERE = Path(__file__).resolve().parent
REPOSITORY = HERE.parent.parent
TARGET = "aarch64-unknown-linux-musl"


def until(condition, seconds=15):
    """The first true answer. Emulation is slow, so it may take a while."""
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        answer = condition()
        if answer:
            return answer
        time.sleep(0.02)
    raise AssertionError(f"nothing after {seconds} s")


def running(word):
    """Whether a process of this computer has the word among its arguments."""
    for path in Path("/proc").glob("[0-9]*/cmdline"):
        try:
            if word.encode() in path.read_bytes().split(b"\0"):
                return True
        except OSError:
            pass
    return False


class Trial(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="trimui-sim-test-")
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)

    def pak(self, script, **files):
        pak = self.folder / "given/Tools/tg5040/Some Test.pak"
        pak.mkdir(parents=True)
        (pak / "launch.sh").write_text("#!/bin/sh\n" + script)
        for name, content in files.items():
            (pak / name).write_bytes(content)
        return pak

    def device(self, pak, **options):
        work = self.folder / "work"
        work.mkdir()
        device = sim.Device(sim.find_pak(pak), work, **options)
        self.addCleanup(device.stop)
        return device

    def run_to_end(self, pak, **options):
        device = self.device(pak, **options)
        device.start()
        code = until(lambda: device.code() is not None and (device.code(),))[0]
        return code, device, device.new_log()


class Card(Trial):
    def test_a_pak_finds_the_card_of_the_device(self):
        pak = self.pak('echo "$0 $PLATFORM $DEVICE $SDCARD_PATH $PWD"\n'
                       'ls -d /mnt/SDCARD/.system/tg5040/bin "$USERDATA_PATH" "$LOGS_PATH" "$SHARED_USERDATA_PATH"\n'
                       'echo kept >"$SDCARD_PATH/result.txt"; ls /home 2>&1; ls /sys/class/net 2>&1\n'
                       'cat /sys/class/graphics/fb0/virtual_size')
        # The folder above it does as well, as pack.sh makes it.
        code, device, log = self.run_to_end(self.folder / "given")
        self.assertEqual(code, 0, log)
        for line in ("/mnt/SDCARD/Tools/tg5040/Some Test.pak/launch.sh tg5040 smartpro /mnt/SDCARD /",
                     "/mnt/SDCARD/.userdata/tg5040/logs", "/mnt/SDCARD/.userdata/shared", "1280,1440",
                     "── On the card: result.txt ──\nkept"):
            self.assertIn(line, log)
        self.assertEqual(log.count("No such file"), 2, "the home folders and the network are not there")
        self.assertEqual((device.card / "result.txt").read_text(), "kept\n")
        self.assertFalse((pak.parent.parent.parent / "result.txt").exists(), "the original stays as it was")

    def test_the_folder_has_to_be_clear(self):
        with self.assertRaisesRegex(sim.Problem, "There is no folder"):
            sim.find_pak(self.folder / "nothing")
        with self.assertRaisesRegex(sim.Problem, "is no pak"):
            sim.find_pak(self.folder)
        pak = self.pak("")
        (pak.parent / "Other.pak").mkdir()
        with self.assertRaisesRegex(sim.Problem, "holds 2 paks"):
            sim.find_pak(self.folder / "given")
        full = self.folder / "full"
        full.mkdir()
        (full / "photo").write_text("precious")
        with self.assertRaisesRegex(sim.Problem, "not empty"):
            self.device(pak, card=full).start()
        self.assertEqual([p.name for p in full.iterdir()], ["photo"])


class Faults(Trial):
    CHECK = 'cd "$(dirname "$0")"\nsha256sum -c files.sha256 || exit 1\necho good\n'

    def checked_pak(self):
        pak = self.pak(self.CHECK, art=b"0123456789")
        sums = subprocess.run(["sha256sum", "art"], cwd=pak, capture_output=True, check=True).stdout
        (pak / "files.sha256").write_bytes(sums)
        return pak

    def test_whole_files_pass(self):
        code, _, log = self.run_to_end(self.checked_pak())
        self.assertEqual(code, 0, log)
        self.assertIn("good", log)

    def test_a_missing_file(self):
        code, _, log = self.run_to_end(self.checked_pak(), remove=["art"])
        self.assertEqual(code, 1)
        self.assertIn("As you asked, art is missing", log)
        self.assertIn("art: FAILED open or read", log)

    def test_a_damaged_file(self):
        code, device, log = self.run_to_end(self.checked_pak(), damage=["art"])
        self.assertEqual(code, 1)
        self.assertIn("art: FAILED\n", log)
        self.assertEqual((device.pak / "art").read_bytes(), b"0123456789", "only the copy is damaged")

    def test_a_missing_start_script(self):
        code, _, log = self.run_to_end(self.pak(""), remove=["launch.sh"])
        self.assertEqual(code, 127, log)

    def test_only_files_of_the_pak_can_be_changed(self):
        outside = self.folder / "given/outside"
        pak = self.pak("")
        outside.write_text("stays")
        with self.assertRaisesRegex(sim.Problem, "has no file"):
            self.device(pak, remove=["../../../outside"]).start()
        self.assertEqual(outside.read_text(), "stays")

    def test_a_pak_that_fails(self):
        code, _, log = self.run_to_end(self.pak("echo what is wrong >&2\nexit 3"))
        self.assertEqual(code, 3)
        self.assertIn("what is wrong", log)

    def test_a_card_that_cannot_be_written(self):
        code, _, _ = self.run_to_end(self.pak('echo x >"$SDCARD_PATH/x" || exit 4'), read_only=True)
        self.assertEqual(code, 4)

    def test_a_program_for_another_processor(self):
        head = b"\x7fELF\x02\x01" + bytes(12) + struct.pack("<H", 62) + bytes(100)
        code, _, log = self.run_to_end(self.pak('"$(dirname "$0")/program"', program=head))
        self.assertEqual(code, 126)
        self.assertIn("program is for another processor", log)


class Screen(Trial):
    def test_the_framebuffer_and_its_second_picture(self):
        device = self.device(self.pak(
            "printf ABCD | dd of=/dev/fb0 bs=4 conv=notrunc 2>&1\n"
            f"printf EFGH | dd of=/dev/fb0 bs=4 seek={sim.WIDTH * sim.HEIGHT} conv=notrunc 2>&1\n"
            "sleep 1\necho 0,720 >/sys/class/graphics/fb0/pan\nsleep 5"))
        device.start()
        self.assertEqual(until(device.screen)[:5], b"ABCD\0")
        self.assertEqual(until(lambda: (device.screen() or b"")[:4] == b"EFGH"), True)

    def test_the_pages_of_show2(self):
        device = self.device(self.pak(
            "show2.elf --mode=daemon --image=none --text='First = 1' --progress=5 &\n"
            "while [ ! -p /tmp/show2.fifo ]; do sleep 0.1; done\n"
            "sleep 0.5; printf 'TEXT:Second: 2\\nPROGRESS:50\\n' >/tmp/show2.fifo\n"
            "sleep 0.5; kill -STOP $!; echo frozen\n"
            "(echo TEXT:Third >/tmp/show2.fifo) &\n"
            "sleep 1; kill -CONT $!; sleep 60"))
        device.start()
        page = until(device.screen)
        self.assertEqual((page["text"], page["progress"], page["texty"]), ("First = 1", "5", "80"))
        page = until(device.screen)
        self.assertEqual((page["text"], page["progress"]), ("Second: 2", "50"))
        until(lambda: "frozen" in device.new_log())
        time.sleep(0.5)
        self.assertIsNone(device.screen(), "a frozen page does not change")


class Buttons(Trial):
    READ = 'dd if=/dev/input/event0 bs=24 count=1 2>/dev/null | od -An -tx2 -j16\n'

    def test_a_press_reaches_only_who_listens(self):
        device = self.device(self.pak("echo ready\nsleep 1\n" + self.READ))
        device.start()
        until(lambda: "ready" in device.new_log())
        # Nobody reads yet, so this one is lost, as on the device.
        device.press("B", True)
        time.sleep(1.5)
        device.press("A", True)
        until(lambda: device.code() == 0)
        self.assertIn(" 0001 0131 0001 0000", device.new_log())

    def test_a_gamepad_acts_as_the_device(self):
        for name, keys in (("event0", "7cdb000000000000 0 0 0 0"), ("event1", "ffffffffffffffff fffffffffffffffe")):
            (self.folder / name / "device/capabilities").mkdir(parents=True)
            (self.folder / name / "device/capabilities/key").write_text(keys)
        os.mkdir(self.folder / "input")
        os.mkfifo(self.folder / "input/event0")
        (self.folder / "input/event1").write_bytes(struct.pack("<qqHHi", 0, 0, 1, 305, 1))
        gamepads = sim.Gamepads(self.folder, self.folder / "input")
        self.addCleanup(gamepads.close)
        gamepads.look()
        self.assertEqual(list(gamepads.open), ["event0"], "a keyboard is not a gamepad")
        with open(self.folder / "input/event0", "wb", buffering=0) as pipe:
            for event in ((1, 305, 1), (3, 0, 9000), (3, 17, -1), (3, 5, 40), (3, 5, 90), (1, 999, 1), (3, 5, 0)):
                pipe.write(struct.pack("<qqHHi", 0, 0, *event))
            self.assertEqual(gamepads.events(), [(1, 305, 1), (3, 17, -1), (3, 5, 255), (3, 5, 0)])


@unittest.skipUnless(shutil.which("Xvfb"), "Xvfb is missing, so no window is tested")
class Windows(Trial):
    @classmethod
    def setUpClass(cls):
        read, write = os.pipe()
        cls.server = subprocess.Popen(
            ["Xvfb", "-displayfd", str(write), "-screen", "0", "1920x1080x24", "-nolisten", "tcp",
             # It ends when the tests do. Tk stays connected until then, so it must not end earlier.
             "-terminate"],
            pass_fds=[write], stderr=subprocess.DEVNULL)
        os.close(write)
        with os.fdopen(read) as file:
            cls.display = f":{file.readline().strip()}"
        cls.before = {name: os.environ.pop(name, None) for name in ("DISPLAY", "WAYLAND_DISPLAY")}
        os.environ["DISPLAY"] = cls.display
        cls.stays = tkinter.Tk()
        cls.stays.withdraw()

    @classmethod
    def tearDownClass(cls):
        for name, value in cls.before.items():
            os.environ.pop(name, None)
            if value is not None:
                os.environ[name] = value

    def window(self, pak, **options):
        window = sim.Window(self.device(pak, **options))
        self.addCleanup(window.root.destroy)
        self.addCleanup(window.close)
        return window

    def wait_for(self, window, word):
        def there():
            window.root.update()
            self.assertIsNone(window.crashed)
            return word in window.status["text"]
        until(there)

    def test_it_says_what_happens_from_start_to_end(self):
        window = self.window(self.pak(
            "echo begun\nshow2.elf --mode=progress --image=none --text=Hello --progress=40 &\n" + Buttons.READ))
        self.assertIn("STARTING", window.status["text"])
        self.assertIn(sim.NOTICE, [child.cget("text") for child in window.root.winfo_children()
                                   if child.winfo_class() == "Label"])
        self.wait_for(window, "RUNNING")
        until(lambda: window.root.update() or window.drawn)
        texts = [window.canvas.itemcget(i, "text") for i in window.canvas.find_all() if window.canvas.type(i) == "text"]
        self.assertEqual(texts, ["Hello"])
        # A key of the keyboard and a click of the mouse do the same.
        window.root.focus_force()
        time.sleep(0.5)
        window.root.update()
        window.root.event_generate("<KeyPress-a>")
        window.root.event_generate("<KeyRelease-a>")
        self.wait_for(window, "FINISHED")
        log = window.log.get("1.0", "end")
        self.assertIn("begun", log)
        self.assertIn("0131 0001", log)

    def test_a_click_presses_a_button(self):
        window = self.window(self.pak("echo ready\n" + Buttons.READ))
        until(lambda: window.root.update() or "ready" in window.log.get("1.0", "end"))
        time.sleep(0.5)
        window.buttons["Start"].event_generate("<ButtonPress-1>")
        self.assertEqual(window.buttons["Start"]["relief"], "sunken")
        self.wait_for(window, "FINISHED")
        self.assertIn("013b 0001", window.log.get("1.0", "end"))

    def test_a_fault_is_named(self):
        window = self.window(self.pak("exit 0"), remove=["launch.sh"])
        self.wait_for(window, "FAILED")
        self.assertIn("error 127 (a file or a program is missing)", window.status["text"])
        self.assertIn("never drew anything", window.status["text"])

    def test_a_trial_that_cannot_start_says_why(self):
        window = self.window(self.pak(""), damage=["no such file"])
        self.wait_for(window, "NOT STARTED")
        self.assertIn("has no file no such file", window.status["text"])

    def test_a_damaged_picture_leaves_the_line(self):
        window = self.window(self.pak(
            'show2.elf --mode=simple --image="$(dirname "$0")/bad" --text=Still &\nsleep 60', bad=b"\x89PNG\r\n\x1a\nxx"))
        until(lambda: window.root.update() or window.drawn)
        self.assertIn("cannot be read", window.log.get("1.0", "end"))

    def test_each_way_to_end_it_ends_every_process(self):
        pak = self.pak("sleep 98765.4321 &\nsetsid sleep 98765.4321 &\nsleep 98765.4321")
        for way in (signal.SIGTERM, signal.SIGKILL, "close"):
            with self.subTest(way=way):
                started = subprocess.Popen([sys.executable, HERE / "sim.py", pak], stdout=subprocess.PIPE, text=True,
                                           env={**os.environ, "TMPDIR": str(self.folder)})
                until(lambda: running("98765.4321"))
                if way == "close":
                    self.close_windows()
                else:
                    started.send_signal(way)
                printed, _ = started.communicate(timeout=15)
                until(lambda: not running("98765.4321"))
                self.assertIn(sim.NOTICE, printed)
                if way != signal.SIGKILL:
                    self.assertEqual(started.returncode, 130)
                    self.assertIn("All of its processes have ended", printed)
                    left = [p.name for p in self.folder.glob("trimui-sim-*")]
                    self.assertEqual(len(left), 1 if way == "close" else 0, "only what SIGKILL left behind")

    def test_a_signal_after_the_end_gives_the_result_of_the_pak(self):
        started = subprocess.Popen([sys.executable, HERE / "sim.py", self.pak("exit 5"), "--card", self.folder / "kept"],
                                   stdout=subprocess.PIPE, text=True)
        self.addCleanup(started.kill)
        until(lambda: (self.folder / "kept/Tools").exists())
        time.sleep(1)
        started.send_signal(signal.SIGTERM)
        printed, _ = started.communicate(timeout=15)
        self.assertEqual(started.returncode, 5)
        self.assertIn("ended with 5", printed)
        self.assertTrue((self.folder / "kept/Tools").exists(), "--card keeps the card")

    def close_windows(self):
        """Asks each window of the simulation to close, as the button of a desktop does."""
        script = ("import tkinter\nroot = tkinter.Tk()\nroot.withdraw()\n"
                  "for name in root.winfo_interps():\n"
                  "    if name.startswith('trimui-sim'):\n"
                  "        root.tk.eval('send {%s} {eval [wm protocol . WM_DELETE_WINDOW]}' % name)\n")
        done = subprocess.run([sys.executable, "-c", script], capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr)


class Arm(Trial):
    """The program that draws the pages of the tests, built for the device."""

    def test_the_program_of_the_speed_test_draws_and_waits_for_a_button(self):
        program = self.folder / "screen"
        without = {name: value for name, value in os.environ.items() if name != "RUSTUP_TOOLCHAIN"}
        try:
            built = subprocess.run(
                ["rustc", "--edition", "2024", "-C", "linker=rust-lld", "--target", TARGET, "-o", program,
                 REPOSITORY / "packaging/trimui/screen.rs"],
                cwd=REPOSITORY, env=without, capture_output=True, text=True)
        except FileNotFoundError:
            self.skipTest("there is no Rust")
        if "can't find crate" in built.stderr:
            self.skipTest(f"Rust has no target {TARGET}")
        self.assertEqual(built.returncode, 0, built.stderr)
        page = (REPOSITORY / "packaging/trimui/done.txt").read_bytes()
        pak = self.pak('cd "$(dirname "$0")"\nexport SCREEN_PAGE=done\n./screen wait Finished. 60',
                       screen=program.read_bytes(), done=page)
        device = self.device(pak, show2=False)
        device.start()
        try:
            picture = until(device.screen, 30)
        except AssertionError as reason:
            self.fail(f"{reason}: {device.new_log()}")
        self.assertGreater(picture.count(b"\xff\xff\xff\xff"), 1000, "white letters")
        until(lambda: device.press("A", True) or device.code() is not None, 30)
        self.assertEqual(device.code(), 0)
        self.assertIn("a button was pressed", device.new_log())


if __name__ == "__main__":
    unittest.main()
