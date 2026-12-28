# Simulated TrimUI Smart Pro

Starts a pak for the TrimUI Smart Pro (NextUI, platform tg5040) in a window on a Linux computer, before it goes onto the card of a device. **It says nothing about speed, heat or battery.** The times that a test prints here are those of an emulated processor.

## Start it

```sh
tools/trimui-sim/sim.py <folder>
```

The folder is a pak (`<name>.pak`), or one that holds a single pak in `Tools/tg5040`, as an unpacked release and `tools/stress/pack.sh` make it. For the stress test, with the art packed first:

```sh
tools/stress/pack.sh /tmp/stress-card
tools/trimui-sim/sim.py /tmp/stress-card
```

The window shows the screen of 1280 × 720, the buttons below it, and the log beside it, or below it on a display narrower than 1800. The log has what the pak prints and what it writes into text files on the card. The last line says STARTING, RUNNING with the time, FINISHED, FAILED with the error, or NOT STARTED with what to do. Closing the window ends every process of the pak. The command ends with the pak's own number, 130 if the pak was still running, and 2 if it could not be started.

| Device | Key |
|---|---|
| D-pad | Arrow keys |
| A, B, X, Y | A, B, X, Y |
| L1, L2, R1, R2 | Q, 1, E, 3 |
| Select, Start, Menu | Space, Enter, M |
| Volume down, up | Page Down, Page Up |

The buttons below the screen can also be clicked. A gamepad works while the window has the focus, by position: its right button is A, its lower one B. It can be plugged in later.

| Option | What it does |
|---|---|
| `--card NEW_FOLDER` | Keeps the card there, to read the results. Without it, the card is deleted at the end |
| `--remove FILE` | Leaves a file of the pak out. Can be repeated |
| `--damage FILE` | Cuts a file of the pak in half. Can be repeated |
| `--read-only-card` | Refuses every write to the card |
| `--without-show2` | Leaves out NextUI's page display, so that a pak has to use the framebuffer |

These change only the copy. The given folder stays as it is.

## How it works

- Bubblewrap makes a closed box without network and without the home folder. In it are a copy of the pak on `/mnt/SDCARD`, empty `.system`, `.userdata` and other folders of NextUI, and the variables that NextUI sets.
- The kernel starts ARM programs with `qemu-aarch64-static`, as a Cortex-A53.
- Our programs write their pictures to `/dev/fb0`. A file of the same size stands in for it, and the window shows the half that `pan` names.
- The pages come from NextUI's `show2.elf`, which draws with SDL. `device/show2.elf` is our own stand-in: it takes the same options and the same lines through its pipe, and the window draws the page. It contains nothing from NextUI, whose licence, PolyForm Noncommercial 1.0.0, does not fit this repository.
- A pipe stands in for the buttons, with the events that Linux gives for a gamepad.

It needs Python 3.11 or later with Tk, `bwrap`, `prlimit` and `qemu-aarch64-static` with its entry in the kernel. On Fedora these are `python3-tkinter`, `bubblewrap`, `util-linux` and `qemu-user-static`. There are no other dependencies: Python's own library has a window, which in Rust would need new crates for the window, the text and the pixels.

## What it cannot show

- Speed, heat, battery, memory limits, the processor's speed and sleep.
- **Programs that need the device's own libraries**, such as SDL programs. The log names them. Only statically linked programs run. A fault that comes from the device's old C library or its Linux 4.9 stays hidden, because the kernel here is that of the computer.
- The shell and its commands are those of the computer, not the device's BusyBox. A command that the device lacks is not noticed.
- How the device's display treats the framebuffer while NextUI's programs draw, its colours, and the exact letters of `show2.elf`.
- The sticks, the power button, sound, vibration and lights. All buttons come from `/dev/input/event0`, and a pak can only read from it: SDL would not recognise it as a gamepad.
- The card's own rules: names there do not tell upper from lower case, and it can be full.
- NextUI's menu, its other programs, and processes that a pak leaves behind: here they end with it.

A pak that works here still has to be tried on the device.

## Tests

```sh
python3 tools/trimui-sim/test_sim.py
```

They need `Xvfb` for a hidden display, and Rust with the target `aarch64-unknown-linux-musl` for one trial with an ARM program. Without these, the tests in question are left out and named.
