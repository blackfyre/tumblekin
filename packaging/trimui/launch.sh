#!/bin/sh
# Measures how fast the simulation runs on the device, and writes the result to the card.
# The screen shows nothing new meanwhile.

cd "$(dirname "$0")" || exit 1
result="${SDCARD_PATH:-/mnt/SDCARD}/Tumblekin speed test.txt"
speed=/sys/devices/system/cpu/cpufreq/policy0

# NextUI's own switch between its normal and its full processor speed.
governor() {
	if command -v governor.sh >/dev/null; then
		governor.sh "$1"
	fi
}

trap 'governor auto' EXIT
trap 'exit 1' HUP INT TERM
governor performance

{
	cat build.txt
	echo "device: ${DEVICE:-unknown}"
	uname -srm
	for threads in 4 2 1; do
		echo
		./measure cost "$threads" sandbox
		if [ -r "$speed/scaling_cur_freq" ]; then
			echo "processor speed after it: $(cat "$speed/scaling_cur_freq") kHz"
		fi
	done
	echo
	echo "finished"
} >"$result" 2>&1
