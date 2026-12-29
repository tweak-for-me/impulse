# For walkrun.sh's DO: the camera goes AFTER seconds after it was found for the first time and is back 3 s later; how long until it is found again.
seen() { grep -a "camera: \|camera is looked" ${out%.txt}.log | cut -c12-120; }
for i in $(seq 60); do grep -qa "camera: Found" ${out%.txt}.log && break; sleep 0.5; done
sleep ${AFTER:-1}; tell blank; sleep 3; date +%T.%3N | sed 's/^/back in memory at /'; tell; sleep ${THEN:-22}; seen
