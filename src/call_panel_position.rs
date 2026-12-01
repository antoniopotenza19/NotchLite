// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Monitor-relative call-panel position. No windows, settings reload or audio I/O.
use crate::assist_layout::{Monitor, ScreenRect};
use std::io::{self, Read};

const FILE: &str = "call-panel-position.json";
const MAX_FILE_BYTES: usize = 1024;
const MAX_OFFSET_DIP: i32 = 32_768;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositionDip {
    pub device: String,
    pub x: i32,
    pub y: i32,
}
impl PositionDip {
    pub fn valid(&self) -> bool {
        valid_device(&self.device)
            && (0..=MAX_OFFSET_DIP).contains(&self.x)
            && (0..=MAX_OFFSET_DIP).contains(&self.y)
    }
}
fn valid_device(device: &str) -> bool {
    !device.is_empty() && !device.contains('\0') && device.encode_utf16().count() <= 128
}

fn parse(bytes: &[u8]) -> Option<PositionDip> {
    if bytes.len() > MAX_FILE_BYTES { return None; }
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let fields = value.as_object()?;
    if fields.get("version")?.as_u64()? != 1 { return None; }
    // Resetting to the automatic anchor is a small regular-file write, not a
    // delete. Any invalid or future format also falls back to automatic placement.
    if fields.len() == 2 && fields.get("anchored").and_then(|v| v.as_bool()) == Some(true) {
        return None;
    }
    if fields.len() != 4 { return None; }
    let position = PositionDip {
        device: fields.get("device")?.as_str()?.to_string(),
        x: fields.get("x_dip")?.as_i64()?.try_into().ok()?,
        y: fields.get("y_dip")?.as_i64()?.try_into().ok()?,
    };
    position.valid().then_some(position)
}

pub fn load() -> Option<PositionDip> {
    let bytes = (|| -> io::Result<Vec<u8>> {
        let file = std::fs::File::open(crate::store::data_dir().join(FILE))?;
        let mut bytes = Vec::new();
        file.take((MAX_FILE_BYTES + 1) as u64).read_to_end(&mut bytes)?;
        Ok(bytes)
    })().ok()?;
    parse(&bytes)
}
pub fn save(position: Option<&PositionDip>) -> io::Result<()> {
    let value = match position {
        Some(position) if position.valid() => serde_json::json!({
            "version": 1, "device": position.device, "x_dip": position.x, "y_dip": position.y,
        }),
        Some(_) => return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid call panel position")),
        None => serde_json::json!({ "version": 1, "anchored": true }),
    };
    crate::store::write_text(FILE, &value.to_string())
}

/// A fit is required for the entire panel, keeping its drag strip reachable.
/// Use wide arithmetic: virtual monitors may have negative global coordinates.
fn limits(work: ScreenRect, width: i32, height: i32) -> Option<(i64, i64)> {
    let work_width = i64::from(work.right) - i64::from(work.left);
    let work_height = i64::from(work.bottom) - i64::from(work.top);
    if width <= 0 || height <= 0 || work_width < i64::from(width) || work_height < i64::from(height) {
        return None;
    }
    Some((work_width - i64::from(width), work_height - i64::from(height)))
}

/// Clamp a live native drag without quantizing its pixel coordinates to DIP.
/// The panel keeps its dimensions; a panel that cannot fit is not moved here.
pub fn clamp_rect(work: ScreenRect, rect: ScreenRect) -> Option<ScreenRect> {
    let width: i32 = (i64::from(rect.right) - i64::from(rect.left)).try_into().ok()?;
    let height: i32 = (i64::from(rect.bottom) - i64::from(rect.top)).try_into().ok()?;
    let (free_x, free_y) = limits(work, width, height)?;
    let left = i64::from(work.left) + (i64::from(rect.left) - i64::from(work.left)).clamp(0, free_x);
    let top = i64::from(work.top) + (i64::from(rect.top) - i64::from(work.top)).clamp(0, free_y);
    Some(ScreenRect {
        left: left.try_into().ok()?, top: top.try_into().ok()?,
        right: (left + i64::from(width)).try_into().ok()?,
        bottom: (top + i64::from(height)).try_into().ok()?,
    })
}

/// Fit a cross-display drag before Windows delivers the destination DPI. This
/// transient rectangle may shrink in physical pixels; logical sizing is applied
/// at WM_DPICHANGED / move completion, never saved as this temporary proposal.
pub fn drag_rect(work: ScreenRect, rect: ScreenRect) -> Option<ScreenRect> {
    let width=(i64::from(rect.right)-i64::from(rect.left)).min(i64::from(work.right)-i64::from(work.left));
    let height=(i64::from(rect.bottom)-i64::from(rect.top)).min(i64::from(work.bottom)-i64::from(work.top));
    clamp_rect(work,ScreenRect{left:rect.left,top:rect.top,
        right:(i64::from(rect.left)+width).try_into().ok()?,bottom:(i64::from(rect.top)+height).try_into().ok()?})
}

/// An explicit drag selects the display under its handle, including primary.
/// A cursor in a topology gap does not request any automatic fallback.
pub fn monitor_at(monitors: &[Monitor], x: i32, y: i32) -> Option<&Monitor> {
    monitors.iter().find(|monitor| x >= monitor.work.left && x < monitor.work.right
        && y >= monitor.work.top && y < monitor.work.bottom)
}

/// Resolve an actually placed panel after a native move/cancel. Select by the
/// greatest physical overlap, not by an automatically relocated HWND identity.
pub fn monitor_for_rect(monitors: &[Monitor], rect: ScreenRect) -> Option<&Monitor> {
    monitors.iter().filter_map(|monitor| {
        let width=(i64::from(rect.right.min(monitor.work.right))-i64::from(rect.left.max(monitor.work.left))).max(0);
        let height=(i64::from(rect.bottom.min(monitor.work.bottom))-i64::from(rect.top.max(monitor.work.top))).max(0);
        let area=i128::from(width)*i128::from(height);
        (area>0).then_some((monitor,area))
    }).max_by_key(|(_,area)|*area).map(|(monitor,_)|monitor)
}

/// Restore the same monitor's DIP offset, clamping after work-area/size changes.
/// `width` and `height` are already physical pixels for the current monitor DPI.
pub fn place(saved: &PositionDip, device: &str, work: ScreenRect, dpi: u32,
    width: i32, height: i32) -> Option<ScreenRect> {
    if !saved.valid() || saved.device != device || dpi == 0 { return None; }
    let (free_x, free_y) = limits(work, width, height)?;
    let px = |dip: i32| (i64::from(dip) * i64::from(dpi) + 48) / 96;
    let left = i64::from(work.left) + px(saved.x).clamp(0, free_x);
    let top = i64::from(work.top) + px(saved.y).clamp(0, free_y);
    Some(ScreenRect {
        left: left.try_into().ok()?, top: top.try_into().ok()?,
        right: (left + i64::from(width)).try_into().ok()?,
        bottom: (top + i64::from(height)).try_into().ok()?,
    })
}

/// Remember a completed native move, never a sequence of intermediate pixels.
/// Out-of-bounds proposals are clamped before converting to the bounded DIP form.
pub fn from_rect(device: &str, work: ScreenRect, dpi: u32, rect: ScreenRect) -> Option<PositionDip> {
    if !valid_device(device) || dpi == 0 { return None; }
    let rect = clamp_rect(work, rect)?;
    let offset_x = i64::from(rect.left) - i64::from(work.left);
    let offset_y = i64::from(rect.top) - i64::from(work.top);
    let dip = |px: i64| -> Option<i32> { ((px * 96 + i64::from(dpi) / 2) / i64::from(dpi)).try_into().ok() };
    let position = PositionDip { device: device.to_string(), x: dip(offset_x)?, y: dip(offset_y)? };
    position.valid().then_some(position)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn work() -> ScreenRect { ScreenRect { left: -1920, top: -1080, right: 0, bottom: 0 } }
    #[test]
    fn preference_requires_a_complete_bounded_versioned_position() {
        let valid = br#"{"version":1,"device":"DISPLAY2","x_dip":24,"y_dip":48}"#;
        assert_eq!(parse(valid), Some(PositionDip { device: "DISPLAY2".into(), x: 24, y: 48 }));
        assert!(parse(br#"{"version":1,"anchored":true}"#).is_none());
        for invalid in [b"{}".as_slice(), &valid[..valid.len()-1],
            br#"{"version":2,"device":"DISPLAY2","x_dip":24,"y_dip":48}"#,
            br#"{"version":1,"device":"DISPLAY2","x_dip":-1,"y_dip":48}"#,
            br#"{"version":1,"device":"DISPLAY2","x_dip":32769,"y_dip":48}"#,
            br#"{"version":1,"device":"DISPLAY2","x_dip":1.5,"y_dip":48}"#,
            br#"{"version":1,"device":"DISPLAY2","x_dip":"24","y_dip":48}"#,
            br#"{"version":1,"device":"","x_dip":24,"y_dip":48}"#,
            br#"{"version":1,"device":"DISPLAY\u0000X","x_dip":24,"y_dip":48}"#,
            br#"{"version":1,"device":"DISPLAY2","x_dip":24,"y_dip":48,"extra":1}"#,
            br#"{"version":1,"device":"DISPLAY2","x_dip":1e20,"y_dip":48}"#] {
            assert!(parse(invalid).is_none());
        }
        assert!(parse(&vec![b' '; MAX_FILE_BYTES+1]).is_none());
        let too_long=serde_json::json!({"version":1,"device":"X".repeat(129),"x_dip":0,"y_dip":0});
        assert!(parse(too_long.to_string().as_bytes()).is_none());
        assert!(valid_device(&"😀".repeat(64)));assert!(!valid_device(&"😀".repeat(65)));
    }
    #[test]
    fn placement_is_monitor_relative_and_keeps_the_entire_panel_inside() {
        let saved=PositionDip{device:"DISPLAY2".into(),x:120,y:80};
        assert_eq!(place(&saved,"DISPLAY2",work(),144,630,720),Some(ScreenRect{left:-1740,top:-960,right:-1110,bottom:-240}));
        assert!(place(&saved,"DISPLAY1",work(),144,630,720).is_none());
        let far=PositionDip{x:MAX_OFFSET_DIP,y:MAX_OFFSET_DIP,..saved};
        assert_eq!(place(&far,"DISPLAY2",work(),192,840,960),Some(ScreenRect{left:-840,top:-960,right:0,bottom:0}));
        let narrow=ScreenRect{left:100,top:200,right:600,bottom:900};
        assert_eq!(place(&far,"DISPLAY2",narrow,96,420,480),Some(ScreenRect{left:180,top:420,right:600,bottom:900}));
    }
    #[test]
    fn completed_moves_clamp_before_dip_conversion_and_roundtrip_at_each_dpi() {
        let pixel_move=ScreenRect{left:-1903,top:-1057,right:-1483,bottom:-577};
        assert_eq!(clamp_rect(work(),pixel_move),Some(pixel_move),"Live movement keeps individual physical pixels");
        let outside=ScreenRect{left:-2200,top:-1300,right:-1780,bottom:-820};
        assert_eq!(clamp_rect(work(),outside),Some(ScreenRect{left:-1920,top:-1080,right:-1500,bottom:-600}));
        assert_eq!(from_rect("DISPLAY2",work(),96,outside),Some(PositionDip{device:"DISPLAY2".into(),x:0,y:0}));
        let outside=ScreenRect{left:100,top:200,right:520,bottom:680};
        assert_eq!(from_rect("DISPLAY2",work(),96,outside),Some(PositionDip{device:"DISPLAY2".into(),x:1500,y:600}));
        for dpi in [96,120,144,192] {
            let original=PositionDip{device:"DISPLAY2".into(),x:123,y:81};
            let placed=place(&original,"DISPLAY2",work(),dpi,420,480).unwrap();
            let restored=from_rect("DISPLAY2",work(),dpi,placed).unwrap();
            assert_eq!(restored,original);
        }
    }
    #[test]
    fn explicit_drag_selects_primary_secondary_and_never_a_topology_gap() {
        let monitors=vec![
            Monitor{device:"SECONDARY".into(),primary:false,work:work()},
            Monitor{device:"PRIMARY".into(),primary:true,work:ScreenRect{left:0,top:0,right:1920,bottom:1040}},
        ];
        assert_eq!(monitor_at(&monitors,-1,-1).unwrap().device,"SECONDARY");
        assert_eq!(monitor_at(&monitors,0,0).unwrap().device,"PRIMARY");
        assert!(monitor_at(&monitors,-1,50).is_none());
        assert!(monitor_at(&monitors,1920,500).is_none());
        let primary=ScreenRect{left:100,top:200,right:730,bottom:920};
        let saved=from_rect("PRIMARY",monitors[1].work,144,primary).unwrap();
        let restored=place(&saved,"PRIMARY",monitors[1].work,144,630,720).unwrap();
        assert!((restored.left-primary.left).abs()<=1&&(restored.top-primary.top).abs()<=1,"DIP round-trip permits one physical pixel at 150% scaling");
        assert_eq!((restored.width(),restored.height()),(primary.width(),primary.height()));
        assert_eq!(monitor_for_rect(&monitors,primary).unwrap().device,"PRIMARY");
        // A missing explicitly chosen display cannot become an implicit primary selection.
        assert!(monitors.iter().find(|m|m.device=="UNPLUGGED").is_none());
        assert!(monitor_for_rect(&monitors,ScreenRect{left:3000,top:0,right:3400,bottom:720}).is_none());
    }
    #[test]
    fn mixed_dpi_crossing_is_not_blocked_by_source_physical_dimensions() {
        let destination=ScreenRect{left:0,top:0,right:1280,bottom:800};
        let old_pixels=ScreenRect{left:100,top:20,right:730,bottom:1100};
        assert!(clamp_rect(destination,old_pixels).is_none());
        let transition=drag_rect(destination,old_pixels).unwrap();
        assert_eq!(transition.height(),800);
        assert_eq!(transition.width(),630);
        let logical_fit=crate::assist_layout::overlay_rects_sized(destination,96,false,true,
            crate::call_panel_size::SizeDip{width:420,height:720}).unwrap().call.unwrap();
        assert_eq!(logical_fit.height(),720);
        assert!(clamp_rect(destination,logical_fit).is_some());
    }
    #[test]
    fn invalid_or_overflowing_geometry_never_becomes_a_saved_position() {
        let saved=PositionDip{device:"DISPLAY2".into(),x:0,y:0};
        for (area,dpi,width,height) in [(work(),0,420,480),(work(),96,0,480),(work(),96,420,0),
            (work(),96,1921,480),(work(),96,420,1081),
            (ScreenRect{left:0,top:0,right:-1,bottom:900},96,420,480)] {
            assert!(place(&saved,"DISPLAY2",area,dpi,width,height).is_none());
        }
        assert!(from_rect("DISPLAY2",work(),0,work()).is_none());
        assert!(from_rect("DISPLAY2",work(),96,ScreenRect{left:i32::MIN,top:0,right:i32::MAX,bottom:480}).is_none());
        assert!(clamp_rect(work(),ScreenRect{left:i32::MIN,top:0,right:i32::MAX,bottom:480}).is_none());
        let vast=ScreenRect{left:i32::MIN,top:i32::MIN,right:i32::MAX,bottom:i32::MAX};
        assert!(from_rect("DISPLAY2",vast,1,ScreenRect{left:0,top:0,right:420,bottom:480}).is_none());
        assert!(place(&PositionDip{x:-1,..saved},"DISPLAY2",work(),96,420,480).is_none());
    }
}
