#!/bin/bash
# Fail when a program needs a newer glibc than Ubuntu 24.04 has. It would not start there.
#   scripts/check-glibc.sh PROGRAM
set -euo pipefail
OLDEST=2.39
NEEDED="$(objdump -T "$1" | grep -oE 'GLIBC_[0-9.]+' | sed 's/GLIBC_//' | sort -Vu | tail -1)"
echo "Needs glibc $NEEDED, allowed is $OLDEST"
if [ "$(printf '%s\n' "$NEEDED" "$OLDEST" | sort -V | tail -1)" != "$OLDEST" ]; then
  echo "::error::This build does not start on Ubuntu 24.04"
  exit 1
fi
