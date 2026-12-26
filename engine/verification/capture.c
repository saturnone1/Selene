// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
#include <windows.h>
#include <stdio.h>
#include <wchar.h>
#include <process.h>
int wmain(int n, wchar_t **args) {
 HANDLE job=CreateJobObjectW(NULL,NULL);
 JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits={0};
 limits.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
 if(!SetInformationJobObject(job,JobObjectExtendedLimitInformation,&limits,sizeof(limits)) || !AssignProcessToJobObject(job,GetCurrentProcess())) return 43;
 wchar_t uri[512]; wchar_t *v[512]; if(n>490)return 4;
 int j=0; v[j++]=L"E:\\MoonParity1e36\\host-ffmpeg.exe";
 for(int i=1;i<n;i++){
  if(i+9<n && !wcscmp(args[i+1],L"f32le") && !wcscmp(args[i+9],L"pipe:0")){v[j++]=L"-re";v[j++]=L"-f";v[j++]=L"lavfi";v[j++]=L"-i";v[j++]=L"anullsrc=r=48000:cl=stereo";i+=9;}else if(!wcscmp(args[i],L"-init_hw_device") && i+7<n && !wcscmp(args[i+6],L"-filter_complex")){
   Sleep(80);v[j++]=L"-f";v[j++]=L"gdigrab";v[j++]=L"-draw_mouse";v[j++]=L"0";v[j++]=L"-framerate";v[j++]=L"30";v[j++]=L"-i";v[j++]=_wgetenv(L"ML_FIXTURE_TITLE");v[j++]=L"-vf";v[j++]=L"scale=640:360";i+=7;
   } else if(!wcscmp(args[i],L"h264_amf")){
   v[j++]=L"libx264";v[j++]=L"-preset";v[j++]=L"ultrafast";v[j++]=L"-tune";v[j++]=L"zerolatency";
  } else if(!wcsncmp(args[i],L"rtp://",6)){
   wchar_t *name=_wgetenv(L"ML_FIXTURE_TITLE");
   int port=42720+10*(name[wcslen(name)-1]-L'A')+(wcscmp(args[i-1],L"96")==0?4:0);
   swprintf(uri,512,L"%ls&localrtpport=%d&localrtcpport=%d",args[i],port,port+1);v[j++]=uri;
  } else v[j++]=args[i];
 }
 v[j]=NULL;
 FILE *f=fopen("E:/Moonlight-QML-151/engine/target/engine-obs.log","a");
 if(f){for(int i=0;i<j;i++)fwprintf(f,L"%ls ",v[i]);fwprintf(f,L"\n");fclose(f);}
 freopen("E:/Moonlight-QML-151/engine/target/engine-obs.err","a",stderr); return _wspawnv(_P_WAIT,v[0],(const wchar_t *const*)v);
}


















