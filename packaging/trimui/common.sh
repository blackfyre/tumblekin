# shellcheck shell=sh
# What the tests for the TrimUI Smart Pro share: pages on the screen, a log, checks of the files and
# the last page. A start script sets `name`, `page`, `minutes`, `parts` and `card`, reads this file
# in the test's own folder, and calls `begin`, `measure_part` and `finish`.
#
# The screen always shows what happens, and each step goes to the log on the card at once. No page
# and no log mean that the start script never ran.
#
# For a trial on another machine: SDCARD_PATH is the card, SCREEN_WAIT the seconds of the last page,
# and SCREEN_ROOT is described in screen.rs.

# shellcheck disable=SC2154
result="$card/$name.txt"
log="$card/$name log.txt"
pipe=/tmp/show2.fifo
picture="${TMPDIR:-/tmp}/tumblekin-page.png"
shown=
failure=

step() {
	echo "$(date '+%Y-%m-%d %H:%M:%S') $*" >>"$log"
	sync
}

stop_page() {
	[ -z "$shown" ] || kill -9 "$shown" 2>/dev/null
	shown=
}

# Shows a page, a line of text and how full the bar is. First with NextUI's own program, which can
# change the line later, then on the framebuffer.
show_page() {
	stop_page
	way="NOTHING, the screen stays blank"
	SCREEN_PAGE="$1"
	if command -v show2.elf >/dev/null; then
		rm -f "$pipe"
		# Without the picture, the line still says what happens.
		./screen picture "$1" "$picture" 2>/dev/null || rm -f "$picture"
		show2.elf --mode=daemon --image="$picture" --text="$2" --progress="$3" --texty=80 \
			--fontsize=26 >/dev/null 2>&1 &
		shown=$!
		tries=0
		# It makes the pipe once it can draw.
		while [ ! -p "$pipe" ] && [ "$tries" -lt 5 ] && kill -0 "$shown" 2>/dev/null; do
			sleep 1
			tries=$((tries + 1))
		done
		if [ -p "$pipe" ]; then
			way="show2.elf"
		else
			stop_page
		fi
	fi
	SCREEN_SHOW2="$shown"
	export SCREEN_PAGE SCREEN_SHOW2
	if [ -z "$shown" ]; then
		if why="$(./screen page "$1" "$2" "$3" 2>&1)"; then
			way="the framebuffer"
		else
			way="$way: $why"
		fi
	fi
}

# It stays until a button is pressed, or for a stated time.
last_page() {
	stays="${SCREEN_WAIT:-120}"
	show_page "$1" "$2 The menu returns after $stays seconds." 100
	step "the last page is $1, shown with $way: $2"
	# It counts down and looks for a button. If it is damaged, the page only waits.
	./screen wait "$2" "$stays" 2>>"$log" || sleep "$stays"
}

# NextUI's own switch between its normal and its full processor speed.
governor() {
	if command -v governor.sh >/dev/null; then
		governor.sh "$1" >>"$log" 2>&1
		step "governor.sh $1 ended with $?"
	else
		step "there is no governor.sh"
	fi
}

ended() {
	code=$?
	stop_page
	rm -f "$picture"
	governor auto
	step "the script ends with $code"
}

begin() {
	# shellcheck disable=SC2154
	show_page "$page" "Starting: the files are checked now" 0
	trap ended EXIT
	trap 'step "a signal stops the script"; exit 1' HUP INT TERM

	[ ! -f "$log" ] || mv -f "$log" "$card/$name log before.txt"
	if ! echo "Log of the $name" >"$log"; then
		log=/dev/null
		last_page card.txt "The test did not start."
		exit 1
	fi
	step "the script started. The page is shown with $way"
	step "in its folder: $(cat build.txt 2>&1)"

	# A damaged copy must not look like a fault of the program.
	if ! command -v sha256sum >/dev/null; then
		step "there is no sha256sum, so the files are not checked"
	elif sha256sum -c files.sha256 >>"$log" 2>&1; then
		step "the files are complete"
	else
		step "A FILE IS DAMAGED OR MISSING: see the lines above. Nothing is measured"
		echo "NOT COMPLETE: a file of the test is damaged. See the log beside this file" >"$result"
		last_page damaged.txt "Copy the folder of the test again."
		exit 1
	fi
	governor performance
	{
		cat build.txt
		echo "device: ${DEVICE:-unknown}"
		uname -srm
		echo "load of other programs at the start: $(cat /proc/loadavg)"
		grep MemAvailable /proc/meminfo
	} >"$result" 2>&1
	SCREEN_BEGAN="$(cut -d. -f1 /proc/uptime)"
	# shellcheck disable=SC2154
	SCREEN_MINUTES="$minutes"
	# The measuring programs call this between two measured things.
	SCREEN=./screen
	export SCREEN SCREEN_BEGAN SCREEN_MINUTES
}

# measure_part <number> <start and end of its share of the bar, in percent> <command>
measure_part() {
	number="$1"
	SCREEN_FROM="$2" SCREEN_TO="$3"
	# shellcheck disable=SC2154
	SCREEN_PART="Part $number of $parts."
	export SCREEN_PART SCREEN_FROM SCREEN_TO
	shift 3
	step "part $number starts: $*"
	echo >>"$result"
	RUST_BACKTRACE=1 "$@" >>"$result" 2>>"$log"
	code=$?
	step "part $number ended with $code (0 good, 3 too slow, 101 a panic, 137 killed, 139 a memory fault)"
	if [ "$code" -ne 0 ]; then
		echo "part $number failed: $code" >>"$result"
		failure="${failure:-Error $code in part $number of $parts.}"
	fi
}

finish() {
	echo >>"$result"
	if [ -z "$failure" ]; then
		echo "finished" >>"$result"
		sync
		last_page done.txt "Finished."
		exit 0
	fi
	echo "NOT COMPLETE: $failure See the log beside this file" >>"$result"
	# Only the kernel's lines about the programs, the memory and the card.
	dmesg 2>/dev/null | grep -E 'stress|measure|Out of memory|FAT-fs|mmcblk' | tail -20 >>"$log"
	last_page error.txt "$failure"
	exit 1
}
