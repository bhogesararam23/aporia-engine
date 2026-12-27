cd "$(dirname "$0")"
for f in GershgorinCircles HeatEquationStep EulerPrimePolynomial RsaRoundTrip; do s=$(date +%s.%N); timeout 200 lake env lean -Dprofiler=true -Dprofiler.threshold=300 -DmaxRecDepth=20000 -DmaxHeartbeats=0 Laws/$f.lean > out.txt 2>&1; c=$?; printf 'SPEED %s %s %.1f\n' "$f" $c "$(echo "$(date +%s.%N) - $s" | bc)"; cut -c1-300 out.txt | head -40; done
