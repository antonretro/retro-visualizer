# Windows x64. Requires Rust stable x86_64-pc-windows-msvc, VS C++ Build Tools,
# MinGW-w64 x64 gcc, gendef and dlltool in PATH, 64-bit VLC 3.0.23 installed,
# and the VLC 3.0.23 source archive extracted beside this file as vlc-3.0.23.
# Source https://download.videolan.org/pub/videolan/vlc/3.0.23/vlc-3.0.23.tar.xz
# Run from the directory containing this file. Cargo resolves serde_json.
$ErrorActionPreference='Stop'
function Confirm-BuildStep {if($LASTEXITCODE){throw "Build failed with exit code $LASTEXITCODE"}}
if(!(Test-Path 'vlc-3.0.23/include/vlc_plugin.h')){throw 'Extract the VLC 3.0.23 sources here first.'}
$env:CARGO_TARGET_DIR=Join-Path $PWD 'target'
New-Item -ItemType Directory -Force player,plugins | Out-Null
cargo build --release
Confirm-BuildStep
Copy-Item target/release/retro.dll player/retro.dll
Copy-Item themes.json player/themes.json
gcc -O2 -c audio.c -o audio.o
Confirm-BuildStep
gcc -O2 -finput-charset=UTF-8 -static -mwindows -municode player.c audio.o player/retro.dll -o "player/Retro Visualizer.exe" -lcomdlg32 -lgdi32 -lole32 -lshell32 -lwinmm -luuid
Confirm-BuildStep
gcc -c -std=gnu11 -O2 '-Ivlc-3.0.23/include' src/bridge.c -o bridge.o
Confirm-BuildStep
gendef "$env:ProgramFiles/VideoLAN/VLC/libvlccore.dll"
Confirm-BuildStep
dlltool -d libvlccore.def -l vlccore.lib
Confirm-BuildStep
cargo build --release --features vlc
Confirm-BuildStep
Copy-Item target/release/retro.dll plugins/libanton_plugin.dll
gcc -O2 -static -mwindows -municode launch.c -o "Retro Visualizer for VLC.exe" -lcomdlg32 -lshell32
Confirm-BuildStep

