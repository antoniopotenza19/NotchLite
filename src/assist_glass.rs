// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Documented DWM policy for the opaque custom call frame. No workers or fades.

use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW,SPI_GETHIGHCONTRAST,SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS};
use crate::assist_style;

#[repr(C)]
struct HighContrast {size:u32,flags:u32,scheme:*mut u16}
fn contrast_setting()->Option<bool> {
    let mut value=HighContrast{size:std::mem::size_of::<HighContrast>() as u32,flags:0,scheme:std::ptr::null_mut()};
    unsafe{SystemParametersInfoW(SPI_GETHIGHCONTRAST,value.size,Some((&mut value as *mut HighContrast).cast()),SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))}.ok()?;
    Some(value.flags&1!=0)
}
// Failure must retain the native accessible frame/palette, not suppress it.
pub fn high_contrast()->bool {contrast_setting().unwrap_or(true)}

fn attributes<T>(hwnd:HWND,attribute:DWMWINDOWATTRIBUTE,value:&T)->bool {
    unsafe{DwmSetWindowAttribute(hwnd,attribute,(value as *const T).cast(),std::mem::size_of::<T>() as u32)}.is_ok()
}

fn custom_frame(graphite:bool,contrast:Option<bool>)->bool {graphite&&contrast==Some(false)}

/// No preference reads: production and hidden diagnostics use the same policy
/// on their own HWND. Success covers NC policy and zero margins, not compositor
/// appearance. Unsupported optional backdrop attributes remain best effort.
pub(crate) fn borderless_frame_policy(hwnd:HWND,custom:bool)->bool {
    if hwnd.is_invalid(){return false;}
    let margins=unsafe{DwmExtendFrameIntoClientArea(hwnd,&MARGINS::default())}.is_ok();
    let _=attributes(hwnd,DWMWA_SYSTEMBACKDROP_TYPE,&DWMSBT_NONE);
    let policy=if custom{DWMNCRP_DISABLED}else{DWMNCRP_USEWINDOWSTYLE};
    let accepted=attributes(hwnd,DWMWA_NCRENDERING_POLICY,&policy);
    accepted&&margins
}

/// Kept as the call overlay's existing frame-update hook. The flat reader is
/// opaque; false reports that no glass material is extended into its client.
pub fn apply(hwnd:HWND,_dpi:u32,graphite:bool)->bool {
    if hwnd.is_invalid(){return false;}
    let custom=custom_frame(graphite,contrast_setting());
    let _=borderless_frame_policy(hwnd,custom);
    let dark_frame=BOOL(i32::from(custom));
    let _=attributes(hwnd,DWMWA_USE_IMMERSIVE_DARK_MODE,&dark_frame);
    let _=attributes(hwnd,DWMWA_WINDOW_CORNER_PREFERENCE,&DWMWCP_DEFAULT);
    let _=attributes(hwnd,DWMWA_CAPTION_COLOR,&if custom{assist_style::BODY.0}else{DWMWA_COLOR_DEFAULT});
    let _=attributes(hwnd,DWMWA_TEXT_COLOR,&if custom{assist_style::TEXT.0}else{DWMWA_COLOR_DEFAULT});
    let border=if custom{DWMWA_COLOR_NONE}else{DWMWA_COLOR_DEFAULT};
    let _=attributes(hwnd,DWMWA_BORDER_COLOR,&border);
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_frame_requires_known_normal_contrast_and_graphite() {
        assert!(custom_frame(true,Some(false)));
        assert!(!custom_frame(true,Some(true)));
        assert!(!custom_frame(true,None));
        assert!(!custom_frame(false,Some(false)));
        assert!(!custom_frame(false,Some(true)));
        assert!(!custom_frame(false,None));
    }
}
