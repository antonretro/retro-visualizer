#define __PLUGIN__ 1
#define MODULE_STRING "anton"
#define _WIN32_WINNT 0x0601
#include <winsock2.h>
#define poll WSAPoll
#include <vlc_common.h>
#include <vlc_plugin.h>
#include <vlc_aout.h>
#include <vlc_filter.h>
#include <vlc_vout.h>
extern void *anton_new(unsigned);
extern void anton_free(void *);
extern int anton_audio(void *,const float *,size_t,unsigned);
extern const unsigned char *anton_pixels(void *);
struct filter_sys_t {vout_thread_t *out; void *rs; unsigned channels; unsigned frames;};
static int Open(vlc_object_t *);
static void Close(vlc_object_t *);
vlc_module_begin()
 set_shortname("Anton")
 set_description("Anton Retro Visualizer")
 set_capability("visualization",0)
 set_callbacks(Open,Close)
 add_shortcut("anton")
vlc_module_end()
static block_t *Audio(filter_t *f,block_t *b) {
 filter_sys_t *s=f->p_sys;
 if (!b || b->i_buffer<sizeof(float) || !anton_audio(s->rs,(const float*)b->p_buffer,b->i_buffer/sizeof(float),s->channels)) return b;
 picture_t *p=vout_GetPicture(s->out);
 if (!p) return b;
 const unsigned char *src=anton_pixels(s->rs);
 if(src && p->i_planes==1 && p->p[0].i_pitch>=384*4 && p->p[0].i_lines>=216) {
  for(unsigned y=0;y<216;y++)memcpy(p->p[0].p_pixels+y*p->p[0].i_pitch,src+y*384*4,384*4);
  p->date=b->i_pts+b->i_length/2;
  vout_PutPicture(s->out,p);
  s->frames++;
 } else picture_Release(p);
 return b;
}
static int Open(vlc_object_t *o){
 filter_t *f=(filter_t*)o;
 unsigned channels=aout_FormatNbChannels(&f->fmt_in.audio);
 if(!channels||!f->fmt_in.audio.i_rate)return VLC_EGENERIC;
 filter_sys_t *s=calloc(1,sizeof *s);
 if(!s)return VLC_ENOMEM;
 s->channels=channels;
 s->rs=anton_new(f->fmt_in.audio.i_rate);
 if(!s->rs){free(s);return VLC_EGENERIC;}
 video_format_t fmt={.i_chroma=VLC_CODEC_RGB32,.i_width=384,.i_height=216,.i_visible_width=384,.i_visible_height=216,.i_sar_num=1,.i_sar_den=1,.i_rmask=0xff0000,.i_gmask=0xff00,.i_bmask=0xff};
 s->out=aout_filter_RequestVout(f,NULL,&fmt);
 if(!s->out){anton_free(s->rs);free(s);return VLC_EGENERIC;}
 f->p_sys=s;
 f->fmt_in.audio.i_format=VLC_CODEC_FL32;
 f->fmt_out.audio=f->fmt_in.audio;
 f->pf_audio_filter=Audio;
 msg_Dbg(f,"Anton visualizer started");
 return VLC_SUCCESS;
}
static void Close(vlc_object_t *o){
 filter_t *f=(filter_t*)o;
 filter_sys_t *s=f->p_sys;
 msg_Dbg(f,"Anton visualizer delivered %u frames",s->frames);
 aout_filter_RequestVout(f,s->out,NULL);
 anton_free(s->rs);free(s);
}
