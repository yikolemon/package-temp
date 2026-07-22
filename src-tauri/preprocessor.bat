@echo off
setlocal enabledelayedexpansion
set "INPUT_FILE="
set "SKIP=0"
for %%a in (%*) do (
    if "!SKIP!"=="1" (
        set "SKIP=0"
    ) else if "%%a"=="-I" (
        set "SKIP=1"
    ) else if "%%a"=="-D" (
        set "SKIP=1"
    ) else if "%%a"=="-U" (
        set "SKIP=1"
    ) else if "%%a"=="-c" (
        set "SKIP=1"
    ) else if "%%a"=="" (
        rem empty
    ) else (
        set "INPUT_FILE=%%a"
    )
)
if defined INPUT_FILE (
    type "!INPUT_FILE!"
) else (
    type con
)
endlocal
