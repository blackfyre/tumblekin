#!/usr/bin/env python3
"""Shows how a pak for the TrimUI Smart Pro (NextUI, platform tg5040) works, on a Linux computer.

It says nothing about speed, heat or battery. README.md beside this file says how to use it and what
else differs from the device.

The pak runs in a closed box of bubblewrap: its own processes, no network, no home folder, and a
copy of the card at /mnt/SDCARD. The kernel starts ARM programs with qemu. A file stands in for the
framebuffer /dev/fb0, a pipe for the buttons, and device/show2.elf for NextUI's page display. The
window reads the first and the last and writes to the pipe.
"""

import argparse
import errno
import os
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
import tkinter
from pathlib import Path

NOTICE = "SIMULATION of the TrimUI Smart Pro. It says nothing about speed, heat or battery."
STAND_INS = Path(__file__).resolve().parent / "device"
QEMU = Path("/proc/sys/fs/binfmt_misc/qemu-aarch64")

WIDTH, HEIGHT = 1280, 720
# The framebuffer holds two pictures of 32 bits for a pixel, one below the other.
ROW = WIDTH * 4
FRAME = ROW * HEIGHT
# No file may grow beyond this, because a file in place of /dev/fb0 does not end where the screen does.
LARGEST_FILE = 256 * 1024 * 1024

KEY, AXIS = 1, 3
HAT_X, HAT_Y, LEFT_TRIGGER, RIGHT_TRIGGER = 16, 17, 2, 5
# Name: type, code and value of Linux when it is pressed, then the key of the computer.
BUTTONS = {
    "Up": (AXIS, HAT_Y, -1, "Up"),
    "Down": (AXIS, HAT_Y, 1, "Down"),
    "Left": (AXIS, HAT_X, -1, "Left"),
    "Right": (AXIS, HAT_X, 1, "Right"),
    "A": (KEY, 305, 1, "A"),
    "B": (KEY, 304, 1, "B"),
    "X": (KEY, 308, 1, "X"),
    "Y": (KEY, 307, 1, "Y"),
    "L1": (KEY, 310, 1, "Q"),
    "L2": (AXIS, LEFT_TRIGGER, 255, "1"),
    "R1": (KEY, 311, 1, "E"),
    "R2": (AXIS, RIGHT_TRIGGER, 255, "3"),
    "Select": (KEY, 314, 1, "Space"),
    "Start": (KEY, 315, 1, "Return"),
    "Menu": (KEY, 316, 1, "M"),
    "Vol -": (KEY, 114, 1, "Next"),
    "Vol +": (KEY, 115, 1, "Prior"),
}
KEY_LABELS = {"Up": "↑", "Down": "↓", "Left": "←", "Right": "→", "Return": "Enter",
              "Next": "Page Down", "Prior": "Page Up"}

ENDINGS = {
    126: "a program could not be started",
    127: "a file or a program is missing",
    134: "a program gave up",
    137: "a program was killed",
    139: "a memory fault",
}


SIGNALS = signal.SIGINT, signal.SIGTERM, signal.SIGHUP


class Problem(Exception):
    """Something that the person who started the simulation can put right."""


def find_pak(folder):
    """The pak that a folder is, or the only one in its Tools/tg5040."""
    folder = Path(folder).resolve()
    if not folder.is_dir():
        raise Problem(f"There is no folder {folder}. Give the folder of a pak, or one with Tools in it.")
    if folder.suffix == ".pak":
        return folder
    paks = sorted(p for p in folder.glob("Tools/tg5040/*.pak") if p.is_dir())
    if len(paks) == 1:
        return paks[0]
    if paks:
        names = "\n".join(f"  {p}" for p in paks)
        raise Problem(f"{folder} holds {len(paks)} paks. Start it again with one of them:\n{names}")
    raise Problem(f"{folder} is no pak, and has none in Tools/tg5040. The name of a pak ends in .pak.")


def about_program(path):
    """For a Linux program: whether it is for the device's processor, and needs system libraries."""
    with open(path, "rb") as file:
        head = file.read(64)
        if head[:4] != b"\x7fELF":
            return None
        # 64 bits, little endian, and the number of the 64-bit ARM processors.
        if len(head) < 64 or head[4:6] != b"\x02\x01" or head[18:20] != b"\xb7\x00":
            return False, False
        (start,), (size, count) = struct.unpack_from("<Q", head, 32), struct.unpack_from("<HH", head, 54)
        file.seek(start)
        table = file.read(size * count)
    kinds = [table[i:i + 4] for i in range(0, len(table), max(size, 1))]
    # An "interpreter" is the loader of the system's libraries.
    return True, b"\x03\x00\x00\x00" in kinds


class Device:
    """The card, the box in which the pak runs, its screen, its buttons and its log."""

    def __init__(self, pak, work, card=None, remove=(), damage=(), read_only=False, show2=True):
        self.pak, self.work, self.read_only = Path(pak), Path(work), read_only
        self.name = self.pak.name.removesuffix(".pak")
        self.card = Path(card) if card else self.work / "card"
        self.show2 = show2
        self.remove, self.damage = remove, damage
        self.process = self.began = self.ended = None
        self.notes = []
        self.read = {}
        self.last_source = None
        # The picture of the framebuffer that was seen last, and when it was written.
        self.shown = None
        self.page_change = None

    # ── Start and end ───────────────────────────────────────────────────

    def start(self):
        if not shutil.which("bwrap"):
            raise Problem("The program bwrap is missing. Install bubblewrap, then start this again.")
        self.make_card()
        self.make_system()
        launch = f"/mnt/SDCARD/Tools/tg5040/{self.pak.name}/launch.sh"
        self.output = open(self.work / "output.txt", "wb")
        # NextUI starts a pak in the same way, from its menu.
        command = [*self.box(), "sh", "-c", '"$1"', "sh", launch]
        self.began = time.monotonic()
        self.process = subprocess.Popen(
            command, stdin=subprocess.DEVNULL, stdout=self.output, stderr=subprocess.STDOUT)

    def make_card(self):
        copy = self.card / "Tools/tg5040" / self.pak.name
        if self.card.exists() and any(self.card.iterdir()):
            raise Problem(f"{self.card} is not empty. Give a new folder for the card.")
        copy.parent.mkdir(parents=True)
        # The card cannot hold links, so their files are copied.
        shutil.copytree(self.pak, copy)
        for folder in ("Bios", "Roms", "Saves", "Cheats", ".system/tg5040/bin", ".system/tg5040/lib",
                       ".userdata/tg5040/logs", ".userdata/shared"):
            (self.card / folder).mkdir(parents=True)
        for change, names in (("remove", self.remove), ("damage", self.damage)):
            for name in names:
                path = (copy / name).resolve()
                if not path.is_relative_to(copy.resolve()) or not path.is_file():
                    raise Problem(f"The pak has no file {name}, so --{change} cannot change it.")
                if change == "remove":
                    path.unlink()
                else:
                    os.truncate(path, path.stat().st_size // 2)
                self.notes.append(f"As you asked, {name} is {'missing' if change == 'remove' else 'cut in half'}.")
        for path in copy.rglob("*"):
            # Everything on the card can be started, whatever its rights were here.
            path.chmod(0o755)
            program = about_program(path) if path.is_file() else None
            name = path.relative_to(copy)
            if program and program[0]:
                if os.uname().machine != "aarch64" and not (
                        QEMU.exists() and QEMU.read_text().startswith("enabled")):
                    raise Problem("This computer cannot start ARM programs. Install qemu-user-static, "
                                  "which also tells the kernel about it, then start this again.")
                if program[1]:
                    self.notes.append(f"{name} needs system libraries of the device. The simulation has "
                                      "none, so it cannot start here. That says nothing about the device.")
            elif program:
                path.chmod(0o644)
                self.notes.append(f"{name} is for another processor. It cannot start on the device, "
                                  "and not here either.")
        for tool in STAND_INS.iterdir():
            if self.show2 or tool.name != "show2.elf":
                shutil.copy(tool, self.card / ".system/tg5040/bin")
                (self.card / ".system/tg5040/bin" / tool.name).chmod(0o755)

    def make_system(self):
        about = self.work / "sys/class/graphics/fb0"
        for folder in (about, self.work / "tmp", self.work / "screen", self.work / "input"):
            folder.mkdir(parents=True)
        for name, text in (("virtual_size", f"{WIDTH},{HEIGHT * 2}"), ("bits_per_pixel", "32"),
                           ("stride", str(ROW)), ("modes", f"U:{WIDTH}x{HEIGHT}p-0"), ("pan", "0,0")):
            (about / name).write_text(text + "\n")
        with open(self.work / "fb0", "wb") as file:
            file.truncate(FRAME * 2)
        self.shown = bytes(FRAME), (self.work / "fb0").stat().st_mtime_ns
        os.mkfifo(self.work / "input/event0")

    def box(self):
        card, system = "/mnt/SDCARD", "/mnt/SDCARD/.system/tg5040"
        user = f"{card}/.userdata/tg5040"
        # What NextUI's own start script sets.
        variables = {
            "PLATFORM": "tg5040", "DEVICE": "smartpro", "IS_NEXT": "yes", "SDCARD_PATH": card,
            "BIOS_PATH": f"{card}/Bios", "ROMS_PATH": f"{card}/Roms", "SAVES_PATH": f"{card}/Saves",
            "CHEATS_PATH": f"{card}/Cheats", "SYSTEM_PATH": system, "CORES_PATH": f"{system}/cores",
            "USERDATA_PATH": user, "SHARED_USERDATA_PATH": f"{card}/.userdata/shared",
            "LOGS_PATH": f"{user}/logs", "HOME": user, "LD_LIBRARY_PATH": f"{system}/lib",
            "PATH": f"{system}/bin:/usr/bin:/bin:/usr/sbin:/sbin",
            # The device's processor. A program with newer instructions fails here too.
            "QEMU_CPU": "cortex-a53",
        }
        return [
            # The computer stays usable, and no file fills its disk.
            "nice", "-n", "10", "prlimit", f"--fsize={LARGEST_FILE}", "--",
            "bwrap", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv",
            *(word for name, value in variables.items() for word in ("--setenv", name, value)),
            "--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin", "--symlink", "usr/sbin", "/sbin",
            "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
            "--ro-bind-try", "/etc/localtime", "/etc/localtime",
            "--proc", "/proc", "--dev", "/dev",
            "--bind", self.work / "fb0", "/dev/fb0", "--bind", self.work / "input", "/dev/input",
            "--bind", self.work / "sys", "/sys", "--bind", self.work / "tmp", "/tmp",
            "--bind", self.work / "screen", "/run/screen",
            "--ro-bind" if self.read_only else "--bind", self.card, card,
            "--chdir", "/",
        ]

    def code(self):
        """The number with which the pak ended, or nothing while it runs."""
        code = self.process.poll() if self.process else None
        if code is not None and self.ended is None:
            self.ended = time.monotonic()
        return code if code is None or code >= 0 else 128 - code

    def seconds(self):
        return int((self.ended or time.monotonic()) - self.began) if self.began else 0

    def stop(self):
        """Ends the box, and with it every process in it."""
        if self.process:
            self.process.kill()
            self.process.wait()
            self.output.close()

    # ── Buttons ─────────────────────────────────────────────────────────

    def send(self, kind, code, value):
        """One event of Linux, and the end of its group. Without a reader it is lost, as there."""
        try:
            pipe = os.open(self.work / "input/event0", os.O_WRONLY | os.O_NONBLOCK)
        except OSError as reason:
            if reason.errno in (errno.ENXIO, errno.ENOENT):
                return
            raise
        now = time.time()
        when = (int(now), int(now % 1 * 1e6))
        try:
            os.write(pipe, struct.pack("<qqHHi", *when, kind, code, value) + struct.pack("<qqHHi", *when, 0, 0, 0))
        except (BlockingIOError, BrokenPipeError):
            pass
        finally:
            os.close(pipe)

    def press(self, name, down):
        kind, code, value, _ = BUTTONS[name]
        self.send(kind, code, value if down else 0)

    # ── What it shows ───────────────────────────────────────────────────

    def screen(self):
        """What is new on the screen: the bytes of a picture, a page of show2.elf, or nothing."""
        page = self.work / "screen/page"
        try:
            change = page.stat().st_mtime_ns, page.stat().st_ino
            if change != self.page_change:
                self.page_change = change
                pairs = (line.partition(" ") for line in page.read_text(errors="replace").splitlines())
                return {name: value for name, _, value in pairs}
        except FileNotFoundError:
            pass
        try:
            top = int((self.work / "sys/class/graphics/fb0/pan").read_text().split(",")[1])
        except (OSError, ValueError, IndexError):
            top = 0
        with open(self.work / "fb0", "rb") as file:
            file.seek(ROW * min(max(top, 0), HEIGHT))
            when = os.fstat(file.fileno()).st_mtime_ns
            picture = file.read(FRAME).ljust(FRAME, b"\0")
        # The same picture counts again if it was written again, because a page can be over it.
        if (picture, when) == self.shown:
            return None
        self.shown = picture, when
        return picture

    def new_log(self):
        """What the pak printed and wrote into text files on the card since the last call."""
        text = "".join(f"[simulation] {note}\n" for note in self.notes)
        self.notes = []
        files = [self.work / "output.txt", *sorted(self.card.glob("*.txt")),
                 *sorted(self.card.glob(".userdata/tg5040/logs/*.txt"))]
        for path in files:
            if path.is_symlink() or not path.is_file():
                continue
            begin = self.read.get(path, 0)
            if path.stat().st_size < begin:
                begin = 0
            with open(path, "rb") as file:
                file.seek(begin)
                new = file.read(64 * 1024)
            self.read[path] = begin + len(new)
            if new:
                if self.last_source != path:
                    self.last_source = path
                    source = "Printed by the pak" if path.name == "output.txt" else f"On the card: {path.name}"
                    text += f"\n── {source} ──\n"
                text += new.decode(errors="replace")
        return text


class Gamepads:
    """The gamepads of the computer. Linux gives their buttons the same numbers as the device's."""

    CODES = {code for kind, code, _, _ in BUTTONS.values() if kind == KEY and code >= 304}

    def __init__(self, about="/sys/class/input", devices="/dev/input"):
        self.about, self.devices = Path(about), Path(devices)
        self.open, self.pulled = {}, {}

    def look(self):
        """Opens what is new. A keyboard is not a gamepad, so it lacks the button 304."""
        for entry in self.about.glob("event*"):
            try:
                words = (entry / "device/capabilities/key").read_text().split()
                buttons = int("".join(word.zfill(16) for word in words), 16)
                if entry.name not in self.open and buttons >> 304 & 1:
                    self.open[entry.name] = os.open(self.devices / entry.name, os.O_RDONLY | os.O_NONBLOCK)
            except (OSError, ValueError):
                continue

    def events(self):
        """The events that the device would give for them. Sticks are left out."""
        found = []
        for name, file in list(self.open.items()):
            try:
                data = os.read(file, 24 * 64)
            except BlockingIOError:
                continue
            except OSError:
                # It was pulled out.
                os.close(self.open.pop(name))
                continue
            for _, _, kind, code, value in struct.iter_unpack("<qqHHi", data[:len(data) // 24 * 24]):
                if kind == KEY and code in self.CODES and value < 2:
                    found.append((kind, code, value))
                elif kind == AXIS and code in (HAT_X, HAT_Y):
                    found.append((kind, code, value))
                elif kind == AXIS and code in (LEFT_TRIGGER, RIGHT_TRIGGER):
                    # A trigger has many positions here, and two on the device.
                    pulled = 255 if value > 30 else 0
                    if self.pulled.get((name, code), 0) != pulled:
                        self.pulled[name, code] = pulled
                        found.append((kind, code, pulled))
        return found

    def close(self):
        for file in self.open.values():
            os.close(file)
        self.open = {}


def number(text, otherwise):
    try:
        return int(text)
    except (TypeError, ValueError):
        return otherwise


def colour(text, otherwise):
    match = re.fullmatch(r"(?:0[xX]|#)?([0-9a-fA-F]{6})", text or "")
    return f"#{match[1]}" if match else otherwise


class Window:
    def __init__(self, device):
        self.device, self.gamepads = device, Gamepads()
        self.root = root = tkinter.Tk(className="trimui-sim")
        root.title(f"{device.name}: simulated TrimUI Smart Pro")
        root.protocol("WM_DELETE_WINDOW", root.quit)
        root.report_callback_exception = self.crash
        tkinter.Label(root, text=NOTICE, font=("Sans", 12, "bold")).pack(side="top", pady=4)
        self.status = tkinter.Label(root, anchor="w", justify="left", font=("Sans", 12), padx=8, pady=4,
                                    wraplength=WIDTH)
        self.status.pack(side="bottom", fill="x")
        left = tkinter.Frame(root)
        # The log goes below the screen if there is no room beside it.
        left.pack(side="left" if root.winfo_screenwidth() >= 1800 else "top", anchor="n")
        self.canvas = tkinter.Canvas(left, width=WIDTH, height=HEIGHT, bg="black", highlightthickness=0)
        self.canvas.pack()
        row = tkinter.Frame(left)
        row.pack(pady=4)
        self.buttons = {}
        for name, (_, _, _, key) in BUTTONS.items():
            label = f"{name}\n{KEY_LABELS.get(key, key)}"
            button = tkinter.Label(row, text=label, relief="raised", borderwidth=3, padx=7, pady=2)
            button.bind("<ButtonPress-1>", lambda _, name=name: self.press(name, True))
            button.bind("<ButtonRelease-1>", lambda _, name=name: self.press(name, False))
            button.pack(side="left", padx=1)
            self.buttons[name] = button
        frame = tkinter.Frame(root)
        frame.pack(side="left", fill="both", expand=True)
        bar = tkinter.Scrollbar(frame)
        bar.pack(side="right", fill="y")
        self.log = tkinter.Text(frame, width=64, height=8, wrap="word", state="disabled",
                                yscrollcommand=bar.set)
        self.log.pack(side="left", fill="both", expand=True)
        bar.config(command=self.log.yview)

        self.keys = {key.lower(): name for name, (_, _, _, key) in BUTTONS.items()}
        self.held, self.releases = set(), {}
        root.bind_all("<KeyPress>", self.key_down)
        root.bind_all("<KeyRelease>", self.key_up)
        root.bind("<FocusOut>", lambda _: [self.press(name, False) for name in list(self.held)])
        self.picture = self.drawn = None
        self.looked = 0
        self.failure = self.crashed = None
        self.status["text"] = f"STARTING  The files of {device.name} are copied to a card for the trial."
        # The window first, so that it is seen at once.
        root.update()
        self.next = root.after(20, self.start)
        self.heartbeat()

    def heartbeat(self):
        """Without it, Python would not notice a signal while the window has nothing to do."""
        self.beat = self.root.after(200, self.heartbeat)

    def start(self):
        try:
            self.device.start()
        except (Problem, OSError, shutil.Error) as reason:
            self.failure = f"NOT STARTED  {reason}"
            self.status["text"] = self.failure
            return
        self.tick()

    # ── Buttons ─────────────────────────────────────────────────────────

    def press(self, name, down):
        if (name in self.held) == down:
            return
        (self.held.add if down else self.held.discard)(name)
        self.buttons[name]["relief"] = "sunken" if down else "raised"
        if self.device.process:
            self.device.press(name, down)

    def key_down(self, event):
        name = self.keys.get(event.keysym.lower())
        if name:
            # A key that is held goes up and down again and again. The device has none of that.
            if name in self.releases:
                self.root.after_cancel(self.releases.pop(name))
            self.press(name, True)

    def key_up(self, event):
        name = self.keys.get(event.keysym.lower())
        if name and name not in self.releases:
            self.releases[name] = self.root.after(30, lambda: (self.releases.pop(name), self.press(name, False)))

    def read_gamepads(self):
        if time.monotonic() - self.looked > 2:
            self.looked = time.monotonic()
            self.gamepads.look()
        events = self.gamepads.events()
        # In another window, the gamepad belongs to that one.
        if self.root.focus_displayof():
            for event in events:
                self.device.send(*event)

    # ── The screen, the log and the state ───────────────────────────────

    def tick(self):
        # First, so that nothing that was shown or written before the end is missed.
        code = self.device.code()
        self.read_gamepads()
        self.show(self.device.screen())
        text = self.device.new_log()
        if text:
            self.write(text)
        self.status["text"] = self.state(code)
        if code is None or text:
            self.next = self.root.after(66, self.tick)

    def state(self, code):
        minutes, seconds = divmod(self.device.seconds(), 60)
        took = f"{minutes}:{seconds:02}"
        nothing = "" if self.drawn else "  It has drawn nothing yet."
        if code is None:
            return f"RUNNING  {took}  {self.device.name}{nothing}"
        if self.drawn is None:
            nothing = " It never drew anything, so the device would show a blank or an old screen."
        if code == 0:
            return f"FINISHED after {took}. The pak ended without an error.{nothing} The device's menu would return now. Close this window."
        why = f" ({ENDINGS[code]})" if code in ENDINGS else ""
        return (f"FAILED after {took}. The pak ended with error {code}{why}.{nothing} "
                "Read the end of the log, correct the pak, and start this again.")

    def write(self, text):
        # What a person reads further up stays where it is.
        follow = self.log.yview()[1] > 0.99
        self.log["state"] = "normal"
        self.log.insert("end", text)
        self.log.delete("1.0", "end-5000l")
        self.log["state"] = "disabled"
        if follow:
            self.log.see("end")

    def show(self, new):
        if new is None:
            return
        self.drawn = new
        self.canvas.delete("all")
        if isinstance(new, bytes):
            colours = bytearray(WIDTH * HEIGHT * 3)
            # The framebuffer has blue first.
            colours[0::3], colours[1::3], colours[2::3] = new[2::4], new[1::4], new[0::4]
            self.picture = tkinter.PhotoImage(data=b"P6 %d %d 255\n" % (WIDTH, HEIGHT) + colours, format="ppm")
            self.canvas.create_image(0, 0, image=self.picture, anchor="nw")
            return
        self.canvas.create_rectangle(0, 0, WIDTH, HEIGHT, fill=colour(new.get("bgcolor"), "#000000"), width=0)
        image = self.device.work / "screen/image"
        if image.is_file() and not image.is_symlink():
            try:
                self.picture = tkinter.PhotoImage(data=image.read_bytes())
                self.canvas.create_image(WIDTH // 2, HEIGHT // 2, image=self.picture)
            except tkinter.TclError:
                self.write("[simulation] show2.elf got a picture that cannot be read.\n")
        ink = colour(new.get("fontcolor"), "#ffffff")
        self.canvas.create_text(
            WIDTH // 2, HEIGHT * number(new.get("texty"), 80) // 100, text=new.get("text", ""), anchor="n",
            fill=ink, font=("Sans", -min(max(number(new.get("fontsize"), 24), 1), 200), "bold"))
        if new.get("mode") != "simple":
            x, y = WIDTH // 2 - 200, HEIGHT * number(new.get("progressy"), 90) // 100
            full = min(max(number(new.get("progress"), 0), 0), 100)
            self.canvas.create_rectangle(x, y, x + 400, y + 10, fill="#282828", width=0)
            self.canvas.create_rectangle(x, y, x + 4 * full, y + 10, fill=ink, width=0)

    def crash(self, _, reason, __):
        """A fault of the simulation itself ends it, and is not taken for one of the pak."""
        self.crashed = reason
        self.root.quit()

    def close(self):
        self.root.after_cancel(self.next)
        self.root.after_cancel(self.beat)
        self.gamepads.close()
        self.device.stop()


def interrupted(*_):
    raise KeyboardInterrupt


def main(words=None):
    parser = argparse.ArgumentParser(description=NOTICE, epilog="README.md beside this file says more.")
    parser.add_argument("folder", help="the folder of a pak, or a folder with Tools/tg5040/<name>.pak in it")
    parser.add_argument("--card", metavar="NEW_FOLDER", help="keep the card there, to read the pak's results later")
    parser.add_argument("--remove", metavar="FILE", action="append", default=[], help="leave a file of the pak out")
    parser.add_argument("--damage", metavar="FILE", action="append", default=[], help="cut a file of the pak in half")
    parser.add_argument("--read-only-card", action="store_true", help="refuse to write to the card")
    parser.add_argument("--without-show2", action="store_true", help="leave out NextUI's page display show2.elf")
    given = parser.parse_args(words)
    print(NOTICE, flush=True)
    for name in SIGNALS:
        signal.signal(name, interrupted)
    window = None
    try:
        pak = find_pak(given.folder)
        with tempfile.TemporaryDirectory(prefix="trimui-sim-") as work:
            device = Device(pak, work, given.card and Path(given.card).resolve(), given.remove, given.damage,
                            given.read_only_card, not given.without_show2)
            try:
                window = Window(device)
                for name in SIGNALS:
                    signal.signal(name, lambda *_: window.root.quit())
                print(f"Started: {device.name}. Closing the window ends it.", flush=True)
                window.root.mainloop()
                code = device.code()
                if window.crashed:
                    raise window.crashed
            finally:
                if window:
                    window.close()
                device.stop()
            if window.failure:
                raise Problem(window.failure)
            if code is None:
                print(f"Closed while {device.name} was running. All of its processes have ended.")
                return 130
            print(f"{device.name} ended with {code}.")
            return code
    except Problem as reason:
        print(f"Error: {reason}", file=sys.stderr)
        return 2
    except tkinter.TclError as reason:
        print(f"Error: no window can be opened ({reason}). Start this from a desktop.", file=sys.stderr)
        return 2
    except KeyboardInterrupt:
        print("Stopped. All processes of the pak have ended.")
        return 130


if __name__ == "__main__":
    sys.exit(main())
