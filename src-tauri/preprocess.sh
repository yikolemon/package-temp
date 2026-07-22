#!/usr/bin/env bash
# Preprocessor for windres: ignore flags like -I, -D, -U,
# output only the input file content.
for arg in "$@"; do
    if [ -f "$arg" ]; then
        cat "$arg"
        exit 0
    fi
done
cat
