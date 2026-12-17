Retro Visualizer   /   preview 0.1   /   Windows x64

Extract this entire ZIP to a folder you trust. Keep the accompanying files in that folder.
These preview binaries are unsigned. They target 64-bit Windows 10 and 11.
If Windows reports VCRUNTIME140.dll missing, install Microsoft's Visual C++ x64 runtime.
For removal, close the player and remove its extracted folder. No installer is involved.
The patterns contain moving, bright and sometimes rapidly changing colours.

STANDALONE

Launch Retro Visualizer.exe to choose music, or drop one file onto the executable.
Use local MP3, FLAC or WAV files. The player opens the Music folder in its file chooser.
You can also drop another song on the player window or use Windows Open with.
Use the keyboard for controls. Double-click the picture to toggle full screen.

O             Choose another song
Space         Pause, resume or replay a finished song
Left / Right  Switch to a pattern and hold
A             Automatic rotation, changing every 18 seconds
T             Select the last custom pattern (Neon Tide in the starter file)
F / F11       Toggle full screen
Escape        Leave full screen
Up / Down     Player volume
Alt+F4        Close

The Rust renderer runs at 384 by 216 and scales to the window. The Windows shell uses
Win32 and miniaudio. Audio is decoded locally. No VLC installation is required.
VLC EDITION

Use the official 64-bit desktop version of VLC 3.0 installed at
Program Files\VideoLAN\VLC\vlc.exe. Tested with VLC 3.0.23 on Windows.
Extract this whole folder. Open Retro Visualizer for VLC.exe to select a local track,
or drag one song directly onto the launcher. Use VLC's normal playback controls.
The plugin folder is supplied to that one VLC process. Your ordinary VLC shortcut
keeps its original behaviour. No need to copy into Program Files or run as administrator.

The Rust renderer feeds VLC's native video output. The small C interface was built
against VLC 3.0.23. VLC 3's built-in Audio > Visualizations picker has a fixed list.
Selecting a different entry there may switch this effect off. Restart via the included
launcher to enable it again. The portable launcher expects the default desktop install.
VLC 4, 32-bit VLC, Microsoft Store builds and non-Windows systems are untested.
VLC is a separate VideoLAN project. Get it from https://www.videolan.org/vlc/

THEMES

There are 41 built-in presets and one editable example. Quit the player, edit themes.json
and relaunch. Save as UTF-8 without a BOM. Keep the file below 2 MB. Do not put DLLs in
the plugins folder. Themes are local JSON data, never executable code.

Duplicate the object in barswaves and give each copy a different title. The last entry is
the T shortcut in the standalone player. With automatic changes, the extra patterns join
the rotation. Try the standalone T shortcut
for testing your changes before listening through a full VLC rotation.

mode       0 = 20 bars, 1 = 50 bars, 2 = 192 bars, 3 = wave, 4 = dots
trail      0 clears each frame, 1 lets earlier frames fade away
fade       1 to 255. Try 8 for a longer tail or 45 for a shorter one.
gap        Bar separation. Try 0 to 6.
showPeaks  true or false for bar peak markers
bg, c1, c2 Decimal colour values. Enter red + 256 * green + 65536 * blue.
            Each colour component ranges from 0 to 255. A pure red is 255.
            Use a text editor that preserves plain JSON, then reopen your music.

No Windows Media Player effects, DLLs or Microsoft preset data are included.

Build with build.ps1 from this directory. Read the prerequisites in that file.