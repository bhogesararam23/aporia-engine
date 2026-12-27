cd "$(dirname "$0")"
for f in Speed/*.lean; do s=$(date +%s.%N); timeout 60 lake env lean $f > out.txt 2>&1; c=$?; printf '%s %s %.1f\n' "$f" $c "$(echo "$(date +%s.%N) - $s" | bc)"; [ $c = 0 ] || head -5 out.txt | cut -c1-300; done
