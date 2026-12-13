@echo off
rem Builds kojic, the Koji compiler, on Windows (x86-64) from the seed: an executable of the
rem compiler, bootstrap\seed\kojic-windows-x64.gz, as bootstrap/build.sh does elsewhere. Needs
rem PowerShell (to unpack the seed) only: the seed builds the runtime library and the compiler of
rem compiler\, machine code and linking included.
rem
rem     bootstrap\build.cmd    builds build\kojic.exe and build\libkoji_runtime.a
setlocal
cd /d "%~dp0\.."
if not exist build mkdir build

echo unpacking the seed for windows-x64
powershell -NoProfile -Command "$in = [IO.File]::OpenRead('bootstrap\seed\kojic-windows-x64.gz'); $gz = New-Object IO.Compression.GzipStream($in, [IO.Compression.CompressionMode]::Decompress); $out = [IO.File]::Create('build\stage1.exe'); $gz.CopyTo($out); $out.Close(); $gz.Close()" || exit /b 1

echo building the runtime with the seed
build\stage1.exe library -o build\libkoji_stage1.a || exit /b 1

echo building kojic from compiler\
set KOJI_RUNTIME=%CD%\build\libkoji_stage1.a
build\stage1.exe build compiler/main.kj -o build\kojic.exe || exit /b 1
set KOJI_RUNTIME=

echo building the runtime with kojic
build\kojic.exe library -o build\libkoji_runtime.a || exit /b 1

rem Then kojic linked with the runtime it built, so that it has nothing of the seed's.
echo building kojic again, with its runtime
set KOJI_RUNTIME=%CD%\build\libkoji_runtime.a
build\kojic.exe build compiler/main.kj -o build\kojic3.exe || exit /b 1
set KOJI_RUNTIME=
rem Windows can hold the executable that just ran, or the one just written (while it is scanned),
rem for a moment: the move is tried again for up to 10 seconds.
set tries=0
:move
move /y build\kojic3.exe build\kojic.exe > nul 2> nul && goto moved
set /a tries+=1
if %tries% geq 10 (
    move /y build\kojic3.exe build\kojic.exe > nul
    exit /b 1
)
ping -n 2 127.0.0.1 > nul
goto move
:moved

echo done: build\kojic.exe, with build\libkoji_runtime.a next to it
