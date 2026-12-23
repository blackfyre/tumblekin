# Nightly builds

GitHub builds `main` every night at 01:23 UTC, with `.github/workflows/nightly.yml`. The boss asked for this on 23 December 2026.

| Package | Contents | State |
|---|---|---|
| `…-linux-x86_64.tar.gz` | The game with its art. Needs a Wayland desktop, and glibc 2.39 or later | Developed on Linux |
| `…-windows-x86_64.zip` | The game with its art | The tests of the simulation pass on Windows, and the first build started under Wine on Linux. **Nobody has started it on a real Windows yet** |
| `…-trimui-smart-pro-speed-test.zip` | A NextUI pak that measures the speed of the practice level | **Not the game.** Not tried on a device yet |

## Download

1. Sign in to GitHub. Without an account, runs can be seen but not downloaded.
2. Open <https://github.com/blackfyre/tumblekin/actions/workflows/nightly.yml>.
3. Open the newest run with a green tick.
4. Choose a package under "Artifacts".

GitHub keeps each package for 30 days. Nothing is published as a release.

The packages are not signed, so Windows can warn before the first start. On Windows, replays are in `%LOCALAPPDATA%\tumblekin\replays`, and the system's setting for reduced motion is not read: start the game with `--still` instead.

## Use the pak

The game cannot draw on the TrimUI Smart Pro yet, because its window needs a desktop that the device does not have. The pak answers the first question of a port: is the processor fast enough?

1. Unpack the zip onto the root of the SD card, so that its `Tools` folder joins the one on the card.
2. Start **Tumblekin Speed Test** from Tools on the device.
3. Wait until NextUI's menu returns. The screen shows no progress. If the estimate of 30 ms for a tick is right, it takes about 3 to 5 minutes.
4. Read `Tumblekin speed test.txt` on the root of the SD card.

It runs 30 seconds of the practice level with up to 36 walkers, with 4, 2 and 1 threads. A tick must take less than 16.7 ms for full speed, and drawing has to fit in that time too.

## Start a build by hand

```sh
gh workflow run nightly.yml
```

## Good to know

- A replay belongs to one build, so a nightly build cannot open the replays of another one.
- The run tests the whole workspace on Linux and the simulation on Windows. It does not replace the checks in `AGENTS.md`: it runs no formatter, no lint and no `cargo deny`.
- Actions are pinned to a commit, and the workflow can only read the repository.
- GitHub stops a schedule in a public repository after 60 days without a change. It can be switched on again on the page of the workflow.
- `about.toml` lists the accepted licences for `THIRD-PARTY-LICENCES.txt` in the packages. Keep it equal to the list in `deny.toml`. The run fails when a crate has another licence.
