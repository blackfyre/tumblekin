#!/bin/sh
# Questions 2 and 4: times, with the load of the other programs beside each one.
# Usage: times.sh <load | a | cost [pairs]>. Waits for each run, but not for ever, until few of the
# processors are busy, and prints how busy they were.
cd "$(dirname "$0")" || exit 1
s=target/sessions
busy() { # processors in use over one second, by all programs
    a=$(head -n 1 /proc/stat); sleep 1; b=$(head -n 1 /proc/stat)
    echo "$a $b" | awk -v n="$(nproc)" '{
        for (i = 2; i <= 9; i++) x += $i; for (i = 13; i <= 20; i++) y += $i
        printf "%.1f", n * (1 - ($16 + $17 - $5 - $6) / (y - x)) }'
}
total() { # hundredths of a second that all processors have worked
    awk 'NR == 1 { print $2 + $3 + $4 + $7 + $8 + $9 }' /proc/stat
}
cost() { # one run, with the processors that other programs used on average while it ran
    for _ in $(seq 60); do
        [ "$(echo "$(busy) < 0.7" | bc)" = 1 ] && break
    done
    a=$(total)
    result=$(/usr/bin/time -f '%e %U %S' -o target/own "$1" cost 4 | head -n 1)
    echo "$a $(total) $(cat target/own)" |
        awk -v r="$result" '{ printf "%s | others used %.2f processors\n", r, (($2 - $1) / 100 - $4 - $5) / $3 }'
}
run() {
    for _ in $(seq 150); do
        before=$(busy)
        [ "$(echo "$before < 2" | bc)" = 1 ] && break
        sleep 1
    done
    result=$("$@" 2>&1 | head -n 1)
    echo "$result | other processors busy before: $before, after: $(busy)"
}
case $1 in
load) for _ in $(seq 10); do for scene in practice reference; do run target/release/trial time $s/$scene 18000; done; done ;;
a) for scene in practice reference; do for _ in 1 2 3; do
    run sh -c "/usr/bin/time -f '%e s to play 18,000 ticks again ($scene)' target/release/trial resume $s/$scene 18000 a 4 0 2>&1 | tail -n 1"
done; done ;;
cost) for _ in $(seq "${2:-6}"); do
    echo "shipped: $(cost ../../target/release/measure)"
    echo "trial:   $(cost target/release/measure)"
done ;;
*) echo "usage: times.sh <load | a | cost>"; exit 2 ;;
esac
