
#include <windows.h>
#include <shlobj.h>
#include <commdlg.h>
#include <shellapi.h>
#include <stdio.h>
#include "miniaudio.h"
extern void* anton_new(unsigned);
extern void anton_free(void*);
extern int anton_audio(void*,const float*,size_t,unsigned);
extern unsigned char* anton_pixels(void*);
extern void anton_name(void*,WCHAR*);
extern void anton_step(void*,int);
static void *engine;
static ma_decoder dec;
static ma_device dev;
static volatile LONG paused,done;
static int active,full;static float level=0.55f;
static float samples[16384];static unsigned used=0;
static SRWLOCK lock=SRWLOCK_INIT;
static HWND win;static RECT restore;
static WCHAR title[512]=L"Retro Visualizer",folder[MAX_PATH],home[MAX_PATH];
static HFONT font,small;
static void feed(ma_device *d,void*out,const void*in,ma_uint32 n){
 (void)d;(void)in;
 memset(out,0,8*n);
 if(InterlockedCompareExchange(&paused,0,0))return;
 ma_uint64 got=0;ma_decoder_read_pcm_frames(&dec,out,n,&got);
 if(!got){InterlockedExchange(&done,1);return;}
 if(TryAcquireSRWLockExclusive(&lock)){
  unsigned count=(unsigned)got*2;
  if(count<=16384){if(used+count>16384)used=0;memcpy(samples+used,out,count*sizeof(float));used+=count;}
  ReleaseSRWLockExclusive(&lock);
 }
}
static void stop(void){if(active){ma_device_uninit(&dev);ma_decoder_uninit(&dec);active=0;}used=0;}
static void play(const WCHAR *path){
 stop();
 ma_decoder_config cfg=ma_decoder_config_init(ma_format_f32,2,48000);
 if(ma_decoder_init_file_w(path,&cfg,&dec)!=MA_SUCCESS){wcscpy(title,L"Choose a local MP3, FLAC or WAV file");return;}
 ma_device_config dc=ma_device_config_init(ma_device_type_playback);
 dc.playback.format=ma_format_f32;dc.playback.channels=2;dc.sampleRate=48000;dc.dataCallback=feed;
 if(ma_device_init(NULL,&dc,&dev)!=MA_SUCCESS){ma_decoder_uninit(&dec);wcscpy(title,L"Audio output unavailable");return;}
 active=1;paused=done=0;
 ma_device_set_master_volume(&dev,level);
 if(ma_device_start(&dev)!=MA_SUCCESS){stop();wcscpy(title,L"Cannot start audio");return;}
 const WCHAR *base=wcsrchr(path,L'\\');base=base?base+1:path;const WCHAR *slash=wcsrchr(base,L'/');if(slash)base=slash+1;
 wcsncpy(title,base,490);title[490]=0;
 WCHAR *dot=wcsrchr(title,L'.');if(dot)*dot=0;
 SetWindowText(win,title);
}
static void choose(void){
 WCHAR path[4096]={0};OPENFILENAME o={sizeof(o)};
 o.hwndOwner=win;o.lpstrFilter=L"Music\0*.mp3;*.wav;*.flac\0All files\0*.*\0";
 o.lpstrFile=path;o.nMaxFile=4096;o.lpstrInitialDir=folder;o.Flags=OFN_FILEMUSTEXIST|OFN_NOCHANGEDIR;
 if(GetOpenFileName(&o))play(path);
}
static void toggle(void){
 if(!full){
  GetWindowRect(win,&restore);MONITORINFO m={sizeof(m)};GetMonitorInfo(MonitorFromWindow(win,MONITOR_DEFAULTTONEAREST),&m);
  SetWindowLong(win,GWL_STYLE,WS_POPUP|WS_VISIBLE);
  RECT r=m.rcMonitor;SetWindowPos(win,NULL,r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_FRAMECHANGED|SWP_NOZORDER);
 }else{
  SetWindowLong(win,GWL_STYLE,WS_OVERLAPPEDWINDOW|WS_VISIBLE);
  SetWindowPos(win,NULL,restore.left,restore.top,restore.right-restore.left,restore.bottom-restore.top,SWP_FRAMECHANGED|SWP_NOZORDER);
 }full=!full;
}
static void draw(HDC dc,RECT r){
 int w=r.right,h=r.bottom,b=full?0:88;
 HDC buf=CreateCompatibleDC(dc);HBITMAP bm=CreateCompatibleBitmap(dc,w,h);HGDIOBJ prev=SelectObject(buf,bm);
 HBRUSH brush=CreateSolidBrush(RGB(13,14,23));FillRect(buf,&r,brush);DeleteObject(brush);
 BITMAPINFO bi={0};bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);bi.bmiHeader.biWidth=384;bi.bmiHeader.biHeight=-216;bi.bmiHeader.biPlanes=1;bi.bmiHeader.biBitCount=32;
 int ww=min(w,(h-b)*16/9),hh=ww*9/16;
 SetStretchBltMode(buf,HALFTONE);SetBrushOrgEx(buf,0,0,NULL);
 StretchDIBits(buf,(w-ww)/2,(h-b-hh)/2,ww,hh,0,0,384,216,anton_pixels(engine),&bi,DIB_RGB_COLORS,SRCCOPY);
 if(!full){
  SetBkMode(buf,TRANSPARENT);SetTextColor(buf,RGB(248,246,255));
  SelectObject(buf,font);RECT a={24,h-78,w*55/100,h-42};DrawText(buf,title,-1,&a,DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS|DT_NOPREFIX);
  SelectObject(buf,small);WCHAR info[160]={0};anton_name(engine,info);
  RECT c={w*56/100,h-78,w-24,h-42};SetTextColor(buf,RGB(142,219,250));DrawText(buf,info,-1,&c,DT_RIGHT|DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS|DT_NOPREFIX);
  SetTextColor(buf,RGB(191,194,217));RECT k={24,h-40,w-12,h-6};
  DrawText(buf,paused?L"SPACE   Resume        O   Open        ←  →   Theme        A   Auto        T   Custom       F   Full       ↑ ↓   Vol":L"SPACE   Pause        O   Open        ←  →   Theme        A   Auto        T   Custom       F   Full       ↑ ↓   Vol",-1,&k,DT_SINGLELINE|DT_END_ELLIPSIS);
 }
 BitBlt(dc,0,0,w,h,buf,0,0,SRCCOPY);SelectObject(buf,prev);DeleteObject(bm);DeleteDC(buf);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM k,LPARAM l){
 switch(m){
 case WM_GETMINMAXINFO: ((MINMAXINFO*)l)->ptMinTrackSize=(POINT){700,460};return 0;
 case WM_DROPFILES:{WCHAR p[4096];if(DragQueryFile((HDROP)k,0,p,4096))play(p);InvalidateRect(h,NULL,FALSE);DragFinish((HDROP)k);return 0;}
 case WM_LBUTTONDBLCLK:{RECT r;GetClientRect(h,&r);if(full||HIWORD(l)<r.bottom-88)toggle();return 0;}
 case WM_KEYDOWN:
  InvalidateRect(h,NULL,FALSE);
  if(k=='O'){choose();InvalidateRect(h,NULL,FALSE);}
  if(k==VK_UP||k==VK_DOWN){level=max(0.f,min(1.f,level+(k==VK_UP?.05f:-.05f)));if(active)ma_device_set_master_volume(&dev,level);}
  if(k==VK_SPACE){if(done&&active){ma_device_stop(&dev);ma_decoder_seek_to_pcm_frame(&dec,0);done=0;paused=0;ma_device_start(&dev);}else InterlockedExchange(&paused,!paused);}
  if(k=='F'||k==VK_F11||(k==VK_ESCAPE&&full))toggle();
  if(k==VK_LEFT||k==VK_RIGHT||k=='A'||k=='T')anton_step(engine,k=='T'?2:k=='A'?0:k==VK_LEFT?-1:1);
  return 0;
 case WM_TIMER:{
  float local[16384];AcquireSRWLockExclusive(&lock);unsigned n=used;memcpy(local,samples,n*sizeof(float));used=0;ReleaseSRWLockExclusive(&lock);
  if(n)anton_audio(engine,local,n,2);
  if(done&&!paused){InterlockedExchange(&paused,1);InvalidateRect(h,NULL,FALSE);}
  if(n)InvalidateRect(h,NULL,FALSE);return 0;
 }
 case WM_PRINTCLIENT:case WM_PRINT:{RECT r;GetClientRect(h,&r);draw((HDC)k,r);return 0;}
 case WM_PAINT:{PAINTSTRUCT ps;HDC dc=BeginPaint(h,&ps);RECT r;GetClientRect(h,&r);if(r.right>0&&r.bottom>90)draw(dc,r);EndPaint(h,&ps);return 0;}
 case WM_DESTROY:PostQuitMessage(0);return 0;
 }
 return DefWindowProc(h,m,k,l);
}
int WINAPI wWinMain(HINSTANCE inst,HINSTANCE prior,LPWSTR cmd,int mode){
 SetProcessDPIAware();engine=anton_new(48000);if(!engine)return 1;
 SHGetFolderPath(NULL,CSIDL_MYMUSIC,NULL,0,folder);
 WNDCLASS cls={0};cls.style=CS_DBLCLKS;cls.hInstance=inst;cls.hCursor=LoadCursor(NULL,IDC_ARROW);cls.lpfnWndProc=proc;cls.lpszClassName=L"AntonRetroPlayer";RegisterClass(&cls);
 font=CreateFont(-23,0,0,0,600,0,0,0,DEFAULT_CHARSET,0,0,CLEARTYPE_QUALITY,0,L"Segoe UI");
 small=CreateFont(-16,0,0,0,500,0,0,0,DEFAULT_CHARSET,0,0,CLEARTYPE_QUALITY,0,L"Segoe UI");
 win=CreateWindowEx(WS_EX_ACCEPTFILES,cls.lpszClassName,title,WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,976,667,NULL,NULL,inst,NULL);
 if(!win)return 2;
 ShowWindow(win,mode);SetTimer(win,1,31,NULL);
 int argc;WCHAR**argv=CommandLineToArgvW(GetCommandLine(),&argc);
 if(argc>1)play(argv[1]);else choose();InvalidateRect(win,NULL,FALSE);LocalFree(argv);
 MSG msg;while(GetMessage(&msg,NULL,0,0)>0){TranslateMessage(&msg);DispatchMessage(&msg);}
 stop();anton_free(engine);DeleteObject(font);DeleteObject(small);return 0;
}
