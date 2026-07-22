#!/usr/bin/env bash
# gcc wrapper that only supports -E (preprocess) by using cat
# This works around the broken MinGW gcc for windres preprocessing
ARGS=()
SKIP=false
INPUT_FILE=""
for arg in "$@"; do
    if [ "$SKIP" = true ]; then
        SKIP=false
        continue
    fi
    if [ "$arg" = "-E" ] || [ "$arg" = "--preprocess" ]; then
        continue
    fi
    if [ "$arg" = "-o" ]; then
        SKIP=true
        continue  
    fi
    ARGS+=("$arg")
done
for arg in "${ARGS[@]}"; do
    if [ -f "$arg" ]; then
        INPUT_FILE="$arg"
    fi
done
if [ -n "$INPUT_FILE" ]; then
    cat "$INPUT_FILE"
else
    cat
fi
