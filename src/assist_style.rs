// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Call-reader roles. Opaque reading surfaces accompany the native glass frame.
use windows::core::PCWSTR;
use windows::Win32::Foundation::COLORREF;

// Native text metrics differ from the authored bitmap; this size is calibrated
// against the reference's actual ink and wrapping, rather than its font number.
pub const BODY_DIP:i32=18;
pub const UI_DIP:i32=14;
pub const TITLE_DIP:i32=16;
pub const LABEL_DIP:i32=13;
pub const GLASS_EDGE_DIP:u32=8;
pub const GLASS_HEADER_DIP:u32=56;
pub const CORNER_DIP:i32=28;

/// A system font, already used by the notch. GDI performs system substitution
/// on Windows versions where the variable family is unavailable.
pub fn font_family()->PCWSTR {crate::gfx::ui_font_family()}

const fn rgb(value:u32)->COLORREF {
    COLORREF(((value>>16)&255)|(value&0x00ff00)|((value&255)<<16))
}
pub const BODY:COLORREF=rgb(0x14171B);
pub const SURFACE:COLORREF=rgb(0x20262D);
pub const CARD:COLORREF=rgb(0x232A32);
pub const INPUT_WELL:COLORREF=rgb(0x101419);
pub const TEXT:COLORREF=rgb(0xECF0F3);
pub const TRANSCRIPT:COLORREF=rgb(0xC1CAD3);
pub const LISTENING:COLORREF=rgb(0xF48B8B);
pub const OUTER_EDGE:COLORREF=rgb(0x49515B);
pub const SECONDARY:COLORREF=rgb(0xA6B0BA);
pub const BORDER:COLORREF=rgb(0x3B4654);
pub const ACCENT:COLORREF=rgb(0x8FA8B9);

#[cfg(test)]
mod tests {
    use super::*;
    fn luminance(color:COLORREF)->f64 {
        let channel=|shift:u32|{
            let value=f64::from((color.0>>shift)&255)/255.0;
            if value<=0.04045 {value/12.92}else{((value+0.055)/1.055).powf(2.4)}
        };
        channel(0)*0.2126+channel(8)*0.7152+channel(16)*0.0722
    }
    fn contrast(a:COLORREF,b:COLORREF)->f64 {
        let (a,b)=(luminance(a),luminance(b));
        (a.max(b)+0.05)/(a.min(b)+0.05)
    }
    #[test]
    fn reader_and_secondary_text_keep_aa_contrast_on_opaque_surfaces() {
        for surface in [BODY,SURFACE,CARD,INPUT_WELL] {
            for ink in [TEXT,TRANSCRIPT,SECONDARY,ACCENT] {
                assert!(contrast(ink,surface)>=4.5,"Text must remain readable without a backdrop");
            }
        }
        assert!(contrast(BODY,ACCENT)>=4.5,"Primary action keeps dark readable text");
    }
}
