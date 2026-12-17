#include <windows.h>
#include <shlobj.h>
#include <shellapi.h>
#include <commdlg.h>
#include <stdio.h>
int WINAPI wWinMain(HINSTANCE a,HINSTANCE b,LPWSTR cmd,int show){
 WCHAR exe[MAX_PATH],dir[MAX_PATH],file[8192]={0},opts[9000],plugins[MAX_PATH+40],themes[MAX_PATH+40],folder[MAX_PATH];
 if(!GetEnvironmentVariableW(L"ProgramW6432",dir,MAX_PATH))SHGetFolderPathW(NULL,CSIDL_PROGRAM_FILES,NULL,0,dir);
 if(swprintf(exe,MAX_PATH,L"%ls\\VideoLAN\\VLC\\vlc.exe",dir)<0||GetFileAttributesW(exe)==INVALID_FILE_ATTRIBUTES){
 MessageBoxW(NULL,L"Install VLC 3 for 64-bit Windows in Program Files, then open Retro Visualizer again.",L"Retro Visualizer",MB_ICONINFORMATION);return 1;}
 if(GetModuleFileNameW(NULL,dir,MAX_PATH)>=MAX_PATH)return 2;
 *wcsrchr(dir,L'\\')=0;
 swprintf(plugins,MAX_PATH+40,L"%ls\\plugins",dir);
 swprintf(themes,MAX_PATH+40,L"%ls\\themes.json",dir);
 SetEnvironmentVariableW(L"VLC_PLUGIN_PATH",plugins);
 SetEnvironmentVariableW(L"RETRO_THEME_FILE",themes);
 int n;WCHAR**v=CommandLineToArgvW(GetCommandLineW(),&n);
 if(n>1){DWORD len=GetFullPathNameW(v[1],8192,file,NULL);if(!len||len>=8192)return 2;}
 else{
 SHGetFolderPathW(NULL,CSIDL_MYMUSIC,NULL,0,folder);
 OPENFILENAMEW f={sizeof(f)};f.lpstrFile=file;f.nMaxFile=8192;f.lpstrInitialDir=folder;
 f.lpstrFilter=L"Music\0*.flac;*.mp3;*.wav;*.ogg;*.m4a;*.opus;*.aac;*.wma\0All files\0*.*\0";
 f.Flags=OFN_FILEMUSTEXIST|OFN_NOCHANGEDIR;if(!GetOpenFileNameW(&f))return 0;
 }
 LocalFree(v);
 if(wcschr(file,L'"')||GetFileAttributesW(file)==INVALID_FILE_ATTRIBUTES)return 2;
 swprintf(opts,9000,L"\"%ls\" --no-one-instance --audio-visual=anton --no-video-title-show \"%ls\"",exe,file);
 STARTUPINFOW si={sizeof(si)};PROCESS_INFORMATION pi;
 *wcsrchr(exe,L'\\')=0;
 if(!CreateProcessW(NULL,opts,NULL,NULL,FALSE,0,NULL,exe,&si,&pi)){MessageBoxW(NULL,L"VLC could not start.",L"Retro Visualizer",MB_ICONERROR);return 3;}
 CloseHandle(pi.hThread);CloseHandle(pi.hProcess);return 0;
}
