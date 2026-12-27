// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub type DialogControl<'a> = (u16, u16, u16, u16, u16, u16, u32, &'a str);

pub fn template(
    title: &str,
    width: u16,
    height: u16,
    controls: &[DialogControl<'_>],
    rtl: bool,
    label: fn(&str) -> &str,
) -> Vec<u32> {
    let style = WS_POPUP
        | WS_CAPTION
        | WS_SYSMENU
        | DS_MODALFRAME as u32
        | DS_SETFONT as u32
        | DS_CENTER as u32;
    let ex_style = if rtl {
        WS_EX_LAYOUTRTL | WS_EX_RTLREADING
    } else {
        0
    };
    let mut words = vec![
        style as u16,
        (style >> 16) as u16,
        ex_style as u16,
        (ex_style >> 16) as u16,
        controls.len() as u16,
        0,
        0,
        width,
        height,
        0,
        0,
    ];
    words.extend(wide(label(title)));
    words.push(9);
    words.extend(wide("Segoe UI"));
    for &(class, id, x, y, w, height, flags, text) in controls {
        if words.len() % 2 != 0 {
            words.push(0);
        }
        let style = WS_CHILD | WS_VISIBLE | flags;
        words.extend([
            style as u16,
            (style >> 16) as u16,
            0,
            0,
            x,
            y,
            w,
            height,
            id,
            0xffff,
            class,
        ]);
        words.extend(wide(if class == 0x81 { text } else { label(text) }));
        words.push(0);
    }
    // Dialog templates must start on a DWORD boundary.
    words
        .chunks(2)
        .map(|w| w[0] as u32 | ((w.get(1).copied().unwrap_or(0) as u32) << 16))
        .collect()
}

// `parent` is an opaque window handle that is only passed to the OS, never dereferenced.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn select(
    parent: HWND,
    labels: &[&str],
    title: &str,
    prompt: &str,
    apply: &str,
    cancel: &str,
    rtl: bool,
) -> Result<Option<usize>, String> {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    if parent.is_null() || labels.is_empty() {
        return Ok(None);
    }
    let template = template(
        title,
        254,
        210,
        &[
            (0x82, 101, 8, 7, 238, 12, 0, prompt),
            (
                0x83,
                102,
                8,
                22,
                238,
                153,
                WS_VSCROLL
                    | WS_TABSTOP
                    | WS_BORDER
                    | LBS_NOTIFY as u32
                    | LBS_NOINTEGRALHEIGHT as u32,
                "",
            ),
            (
                0x80,
                1,
                134,
                185,
                54,
                16,
                WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
                apply,
            ),
            (0x80, 2, 192, 185, 54, 16, WS_TABSTOP, cancel),
        ],
        rtl,
        |s| s,
    );
    let result = unsafe {
        DialogBoxIndirectParamW(
            GetModuleHandleW(std::ptr::null()),
            template.as_ptr().cast(),
            parent,
            Some(action_proc),
            &labels as *const &[&str] as isize,
        )
    };
    match result {
        -1 => Err(std::io::Error::last_os_error().to_string()),
        0 => Ok(None),
        n => Ok(usize::try_from(n - 1).ok().filter(|i| *i < labels.len())),
    }
}

unsafe extern "system" fn action_proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            WM_INITDIALOG => {
                let labels = *(l as *const &[&str]);
                for label in labels {
                    let value: Vec<u16> = label.encode_utf16().chain(Some(0)).collect();
                    SendDlgItemMessageW(h, 102, LB_ADDSTRING, 0, value.as_ptr() as isize);
                }
                SendDlgItemMessageW(h, 102, LB_SETCURSEL, 0, 0);
                1
            }
            WM_COMMAND
                if w as u16 == IDOK as u16
                    || (w as u16 == 102 && (w >> 16) as u32 == LBN_DBLCLK) =>
            {
                let i = SendDlgItemMessageW(h, 102, LB_GETCURSEL, 0, 0);
                if i >= 0 {
                    EndDialog(h, i + 1);
                }
                1
            }
            WM_CLOSE | WM_COMMAND if msg == WM_CLOSE || w as u16 == IDCANCEL as u16 => {
                EndDialog(h, 0);
                1
            }
            _ => 0,
        }
    }
}

// `parent` is an opaque window handle that is only passed to the OS, never dereferenced.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn search_commands(parent:HWND, labels:&[&str], ko:bool, rtl:bool)->Result<i32,String>{
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    let title=if ko {"명령 검색"} else {"Find a command"};
    let hint=if ko {"↑ ↓  이동      Enter  실행      Esc  닫기"}else{"↑ ↓  Navigate     Enter  Run     Esc  Close"};
    let data=template(title,310,244,&[
        (0x81,101,10,10,290,20,WS_TABSTOP|WS_BORDER|ES_AUTOHSCROLL as u32,""),
        (0x83,102,10,36,290,169,WS_TABSTOP|WS_VSCROLL|LBS_NOTIFY as u32|LBS_NOINTEGRALHEIGHT as u32,""),
        (0x82,103,10,216,218,17,0,hint),
        (0x80,1,236,212,64,21,WS_TABSTOP|BS_DEFPUSHBUTTON as u32,if ko {"실행"}else{"Run"})
    ],rtl,|s|s);
    let result=unsafe{DialogBoxIndirectParamW(GetModuleHandleW(std::ptr::null()),data.as_ptr().cast(),parent,
        Some(command_proc),&labels as *const &[&str] as isize)};
    if result<0 {Err(std::io::Error::last_os_error().to_string())}else{Ok(result as i32)}
}
unsafe extern "system" fn command_proc(h:HWND,msg:u32,w:usize,l:isize)->isize{
    unsafe{
        match msg {
            WM_INITDIALOG=>{
                SetWindowLongPtrW(h,GWLP_USERDATA,l);
                windows_sys::Win32::UI::Shell::SetWindowSubclass(GetDlgItem(h,101),Some(search_keys),1,0);
                SendMessageW(h,WM_COMMAND,101|((EN_CHANGE as usize)<<16),0);
                1
            }
            WM_COMMAND if w as u16 == 101 && w>>16==EN_CHANGE as usize=>{
                let ptr=GetWindowLongPtrW(h,GWLP_USERDATA) as *const &[&str];
                if ptr.is_null(){return 0;}
                let mut buf=[0;256];
                let n=GetDlgItemTextW(h,101,buf.as_mut_ptr(),256);
                let query=String::from_utf16_lossy(&buf[..n as usize]).to_lowercase();
                SendDlgItemMessageW(h,102,LB_RESETCONTENT,0,0);
                for (i,label) in (*ptr).iter().enumerate(){
                    if label.to_lowercase().contains(query.trim()){
                        let row=SendDlgItemMessageW(h,102,LB_ADDSTRING,0,wide(label).as_ptr() as isize);
                        if row>=0 {SendDlgItemMessageW(h,102,LB_SETITEMDATA,row as usize,(i+1) as isize);}
                    }
                }
                SendDlgItemMessageW(h,102,LB_SETCURSEL,0,0);
                1
            }
            WM_COMMAND if w as u16==IDOK as u16 || (w as u16==102 && w>>16==LBN_DBLCLK as usize)=>{
                let row=SendDlgItemMessageW(h,102,LB_GETCURSEL,0,0);
                if row>=0 {EndDialog(h,SendDlgItemMessageW(h,102,LB_GETITEMDATA,row as usize,0));}
                1
            }
            WM_CLOSE|WM_COMMAND if msg==WM_CLOSE||w as u16==IDCANCEL as u16=>{EndDialog(h,0);1}
            _=>0
        }
    }
}
unsafe extern "system" fn search_keys(h:HWND,msg:u32,w:usize,l:isize,id:usize,_:usize)->isize{
    use windows_sys::Win32::UI::Shell::{DefSubclassProc,RemoveWindowSubclass};
    unsafe{
        if msg==WM_GETDLGCODE{return DefSubclassProc(h,msg,w,l)|DLGC_WANTARROWS as isize;}
        if msg==WM_KEYDOWN && matches!(w,38|40){return SendDlgItemMessageW(GetParent(h),102,msg,w,l);}
        if msg==WM_NCDESTROY{RemoveWindowSubclass(h,Some(search_keys),id);}
        DefSubclassProc(h,msg,w,l)
    }
}
