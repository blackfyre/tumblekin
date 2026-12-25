#!/bin/sh
# Measures how fast the simulation runs on the TrimUI Smart Pro, and writes the result to the card.
# The screen shows how far it is: see common.sh.

name="Tumblekin speed test"
page=speed.txt
minutes=2
parts=3
card="${SDCARD_PATH:-/mnt/SDCARD}"
speed=/sys/devices/system/cpu/cpufreq/policy0/scaling_cur_freq

if ! cd "$(dirname "$0")" || [ ! -r common.sh ]; then
	echo "The folder of the test is damaged. Copy it to the card again." >"$card/$name log.txt"
	show2.elf --mode=progress --image=none --timeout=30 --texty=50 \
		--text="The folder of the test is damaged. Copy it to the card again."
	exit 1
fi
. ./common.sh

measure() {
	measure_part "$1" "$2" "$3" ./measure cost "$4" sandbox
	if [ -r "$speed" ]; then
		echo "processor speed after it: $(cat "$speed") kHz" >>"$result"
	fi
}

begin
# The shares of the bar are those of the time on 23 December 2026.
measure 1 0 20 4
measure 2 20 50 2
measure 3 50 100 1
finish
