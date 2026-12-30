#!/bin/sh
# Question 3: loads each saved game in new processes with 1, 4 and 16 threads, and compares 3,600
# ticks. Usage: resume.sh <folder> <a | b> <tick>... Prints one line for each run and a verdict.
folder=$1
way=$2
shift 2
echo "$folder, way $way: $(($# * 3)) runs"
for tick in "$@"; do
    for threads in 1 4 16; do echo "$tick $threads"; done
done | xargs -P "${JOBS:-3}" -L 1 sh -c '
    "$(dirname "$0")/target/release/trial" resume "$1" "$3" "$2" "$4" 3600 2>&1' "$0" "$folder" "$way"
status=$?
[ $status = 0 ] && echo "PASSED: all equal" || echo "FAILED: see the lines above"
exit $status
