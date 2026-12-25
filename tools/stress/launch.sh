#!/bin/sh
# Measures full load on the TrimUI Smart Pro for about 6 minutes, and writes the result to the card.
# docs/builds.md says how to use it. The screen shows how far it is: see packaging/trimui/common.sh,
# which pack.sh puts beside this file. STRESS_SHARE shortens a trial on another machine.

name="Tumblekin stress test"
page=stress.txt
minutes=6
parts=3
card="${SDCARD_PATH:-/mnt/SDCARD}"

if ! cd "$(dirname "$0")" || [ ! -r common.sh ]; then
	echo "The folder of the test is damaged. Copy it to the card again." >"$card/$name log.txt"
	show2.elf --mode=progress --image=none --timeout=30 --texty=50 \
		--text="The folder of the test is damaged. Copy it to the card again."
	exit 1
fi
. ./common.sh

begin
measure_part 1 0 40 ./stress ticks "${STRESS_SHARE:-1}"
measure_part 2 40 60 ./stress draw "${STRESS_SHARE:-1}"
measure_part 3 60 100 ./stress heat "${STRESS_SHARE:-1}"
finish
