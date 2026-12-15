#!/usr/bin/env bash
set -u
fail=0
for f in $(find practice -name '*.rs' | sort); do
  bin=/tmp/practice_bin
  if grep -q '#\[test\]' "$f"; then
    rustc --edition 2021 --test "$f" -o "$bin" 2>/tmp/practice_err || { echo "FAIL(build) $f"; cat /tmp/practice_err; fail=1; continue; }
    timeout 10 "$bin" >/tmp/practice_out 2>&1 || { echo "FAIL(test) $f"; cat /tmp/practice_out; fail=1; continue; }
    echo "PASS(test) $f"
  else
    rustc --edition 2021 "$f" -o "$bin" 2>/tmp/practice_err || { echo "FAIL(build) $f"; cat /tmp/practice_err; fail=1; continue; }
    case "$f" in *web_server.rs*) echo "SKIP(run, server) $f"; continue;; esac
    out=$(printf "50\n42\n" | timeout 10 "$bin" 2>&1) || { echo "FAIL(run) $f"; echo "$out"; fail=1; continue; }
    echo "PASS $f :: $(echo "$out" | head -1)"
  fi
done
exit $fail
