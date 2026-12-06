// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Pure secondary-monitor selection and physical-pixel overlay placement.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenRect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }

impl ScreenRect {
    pub fn width(self) -> i32 { self.right.saturating_sub(self.left) }
    pub fn height(self) -> i32 { self.bottom.saturating_sub(self.top) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor { pub device: String, pub primary: bool, pub work: ScreenRect }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementError { MissingSecondary, ChooseSecondary, InsufficientSpace, InvalidGeometry }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayRects { pub dashboard: Option<ScreenRect>, pub call: Option<ScreenRect> }

pub fn select_secondary<'a>(monitors: &'a [Monitor], requested: Option<&str>) -> Result<&'a Monitor, PlacementError> {
    if let Some(device) = requested {
        return monitors.iter().find(|m| !m.primary && m.device == device).ok_or(PlacementError::MissingSecondary);
    }
    let mut candidates = monitors.iter().filter(|m| !m.primary);
    let selected = candidates.next().ok_or(PlacementError::MissingSecondary)?;
    if candidates.next().is_some() { return Err(PlacementError::ChooseSecondary); }
    Ok(selected)
}

/// Reserve the full native notch height, not its animated/clipped capsule.
/// Bounds are already physical screen pixels; overlay_rects adds the DPI gap.
pub fn work_below_main(work: ScreenRect, main: ScreenRect) -> Result<ScreenRect, PlacementError> {
    if work.right <= work.left || work.bottom <= work.top
        || main.right <= main.left || main.bottom <= main.top {
        return Err(PlacementError::InvalidGeometry);
    }
    let intersects = main.left < work.right && main.right > work.left
        && main.top < work.bottom && main.bottom > work.top;
    if !intersects { return Ok(work); }
    if main.bottom >= work.bottom { return Err(PlacementError::InsufficientSpace); }
    Ok(ScreenRect { top: work.top.max(main.bottom), ..work })
}

#[cfg(test)]
pub fn overlay_rects(work: ScreenRect, dpi: u32, dashboard: bool, call: bool) -> Result<OverlayRects, PlacementError> {
    overlay_rects_sized(work, dpi, dashboard, call, crate::call_panel_size::SizeDip::COMPACT)
}

pub fn overlay_rects_sized(work: ScreenRect, dpi: u32, dashboard: bool, call: bool, size: crate::call_panel_size::SizeDip) -> Result<OverlayRects, PlacementError> {
    if !dashboard && !call { return Ok(OverlayRects { dashboard: None, call: None }); }
    if dpi == 0 || !size.valid() || work.right <= work.left || work.bottom <= work.top { return Err(PlacementError::InvalidGeometry); }
    let px = |dip: i64| (dip * i64::from(dpi) + 48) / 96;
    let margin = px(16).max(1);
    let gap = px(16).max(1);
    let available_w = i64::from(work.right) - i64::from(work.left) - margin * 2;
    let available_h = i64::from(work.bottom) - i64::from(work.top) - margin * 2;
    let min_dashboard_w = px(320).max(1);
    let min_call_w = px(300).max(1);
    if available_h < if dashboard { px(520) } else { px(320) } {
        return Err(PlacementError::InsufficientSpace);
    }
    let (dashboard_w, call_w) = match (dashboard, call) {
        (true, true) => {
            if available_w < min_dashboard_w + min_call_w + gap { return Err(PlacementError::InsufficientSpace); }
            let right = px(i64::from(size.width)).min(available_w - min_dashboard_w - gap);
            (px(480).min(available_w - right - gap), right)
        }
        (true, false) if available_w >= min_dashboard_w => (px(480).min(available_w), 0),
        (false, true) if available_w >= min_call_w => (0, px(i64::from(size.width)).min(available_w)),
        _ => return Err(PlacementError::InsufficientSpace),
    };
    let rect = |left: i64, width: i64, preferred_h: i64| -> Result<ScreenRect, PlacementError> {
        let height = px(preferred_h).min(available_h);
        if width <= 0 || height <= 0 || width > i64::from(i32::MAX) || height > i64::from(i32::MAX) { return Err(PlacementError::InvalidGeometry); }
        let top = i64::from(work.top) + margin;
        Ok(ScreenRect {
            left: left.try_into().map_err(|_| PlacementError::InvalidGeometry)?,
            top: top.try_into().map_err(|_| PlacementError::InvalidGeometry)?,
            right: (left + width).try_into().map_err(|_| PlacementError::InvalidGeometry)?,
            bottom: (top + height).try_into().map_err(|_| PlacementError::InvalidGeometry)?,
        })
    };
    Ok(OverlayRects {
        dashboard: if dashboard { Some(rect(i64::from(work.left) + margin, dashboard_w, 700)?) } else { None },
        call: if call { Some(rect(i64::from(work.right) - margin - call_w, call_w, i64::from(size.height))?) } else { None },
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallControlsRects {
    /// Header status, capture scope, concise status, target, context label/input.
    pub information: [ScreenRect; 6],
    pub source_label: ScreenRect,
    pub language_label: ScreenRect,
    pub details: ScreenRect,
    pub source_plane: ScreenRect,
    pub context_plane: ScreenRect,
    pub vocabulary_label: ScreenRect,
    pub vocabulary: ScreenRect,
    pub vocabulary_plane: ScreenRect,
    /// Source and language share the existing dropdown row.
    pub target: ScreenRect,
    pub language: ScreenRect,
    pub resize: ScreenRect,
    pub import: ScreenRect,
    /// Transcript action, AI action, ignore, stop.
    pub buttons: [ScreenRect; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallReaderRects {
    pub status: ScreenRect,
    pub labels: [ScreenRect; 2],
    pub editors: [ScreenRect; 2],
    pub separator: ScreenRect,
    pub answer_toggle: ScreenRect,
    /// One row: resize, explicit AI review, Stop.
    pub buttons: [ScreenRect; 3],
}

/// Setup may temporarily grow to fit both session fields; retain the reader size.
pub fn call_display_size(reader:crate::call_panel_size::SizeDip,controls:bool)->crate::call_panel_size::SizeDip {
    if controls {crate::call_panel_size::SizeDip{width:reader.width.max(520),height:reader.height.max(440)}}else{reader}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CallHeaderRects {
    pub title:Option<ScreenRect>,pub status:ScreenRect,pub language:ScreenRect,
    pub controls:ScreenRect,pub resize:ScreenRect,pub close:ScreenRect,
    /// Physical text baseline shared by native/GDI header roles.
    pub baseline:i32,
}
pub fn call_header_rects(width:i32,dpi:u32)->Result<CallHeaderRects,PlacementError>{
    if dpi==0||dpi>65_535||width<=0{return Err(PlacementError::InvalidGeometry);}
    let px=|dip:i32|((i64::from(dip)*i64::from(dpi)+48)/96)as i32;
    if width<px(298){return Err(PlacementError::InsufficientSpace);}
    let rect=|x:i32,w:i32|ScreenRect{left:x,top:px(crate::assist_style::HEADER_TOP_DIP),right:x+w,bottom:px(crate::assist_style::HEADER_TOP_DIP+crate::assist_style::HEADER_HEIGHT_DIP)};
    let (title,status_x,language_x)=if width>=px(500){(Some(rect(px(24),px(136))),168,250)}
        else if width>=px(420){(Some(rect(px(16),px(114))),138,214)}else{(None,16,100)};
    Ok(CallHeaderRects{title,status:rect(px(status_x),px(if width>=px(420)&&width<px(500){68}else{76})),language:rect(px(language_x),px(50)),
        controls:rect(width-px(128),px(32)),resize:rect(width-px(88),px(32)),close:rect(width-px(48),px(32)),baseline:px(crate::assist_style::HEADER_BASELINE_DIP)})
}

/// A shared header rhythm in reading and setup prevents state-dependent jumps.
pub fn call_reader_header_rects(width:i32,dpi:u32)->Result<CallHeaderRects,PlacementError>{
    call_header_rects(width,dpi)
}

/// Answer first; a shorter live transcript remains visible below it.
pub fn call_reader_rects(width:i32,height:i32,dpi:u32)->Result<CallReaderRects,PlacementError>{
    if width<=0||height<=0||dpi==0{return Err(PlacementError::InvalidGeometry);}
    let px=|dip:i64|((dip*i64::from(dpi)+48)/96).max(1);
    let header=call_reader_header_rects(width,dpi)?;
    let margin=px(24);let content=i64::from(width)-margin*2;
    let rect=|left:i64,top:i64,w:i64,h:i64|->Result<ScreenRect,PlacementError>{
        if w<=0||h<=0{return Err(PlacementError::InsufficientSpace);}
        Ok(ScreenRect{left:left.try_into().map_err(|_|PlacementError::InvalidGeometry)?,top:top.try_into().map_err(|_|PlacementError::InvalidGeometry)?,
            right:(left+w).try_into().map_err(|_|PlacementError::InvalidGeometry)?,bottom:(top+h).try_into().map_err(|_|PlacementError::InvalidGeometry)?})
    };
    let footer=i64::from(height)-px(52);let labels_h=px(18);
    let transcript_h=px(42)+(i64::from(height)-px(360)).max(0)/3;
    let transcript_top=footer-px(16)-transcript_h;
    let label_a=rect(margin,transcript_top-px(24),content,labels_h)?;
    let editor_a=rect(margin,transcript_top,content,transcript_h)?;
    let toggle_w=px(128).min(content-px(64));
    let label_b=rect(margin,px(60),content-toggle_w-px(4),labels_h)?;
    let editor_b=rect(margin,px(88),content,i64::from(label_a.top)-px(20)-px(88))?;
    if transcript_h<px(28)||editor_b.height()<(px(40)as i32){return Err(PlacementError::InsufficientSpace);}
    let separator=rect(margin,i64::from(label_a.top)-px(12),content,1)?;
    let answer_toggle=rect(i64::from(width)-margin-toggle_w,px(52),toggle_w,px(28))?;
    let stop_width=px(80);
    let review_width=px(140).min(content-stop_width-px(16));
    Ok(CallReaderRects{status:header.status,labels:[label_a,label_b],editors:[editor_a,editor_b],separator,answer_toggle,
        buttons:[header.resize,rect(i64::from(width)-margin-review_width,footer,review_width,px(36))?,rect(margin,footer,stop_width,px(36))?]})
}

/// Compact setup shares the reader's 56 DIP header and 40 DIP action row.
pub fn call_controls_rects(width: i32, height: i32, dpi: u32) -> Result<CallControlsRects, PlacementError> {
    if width <= 0 || height <= 0 || dpi == 0 || dpi > 65_535 { return Err(PlacementError::InvalidGeometry); }
    let px = |dip: i64| ((dip * i64::from(dpi) + 48) / 96).max(1);
    let margin = px(24); let gap = px(12);
    let content_width = i64::from(width) - margin * 2;
    if width < px(520) as i32 || height < px(440) as i32 { return Err(PlacementError::InsufficientSpace); }
    let header=call_header_rects(width,dpi)?;
    let rect = |left: i64, top: i64, w: i64, h: i64| -> Result<ScreenRect, PlacementError> {
        if h <= 0 { return Err(PlacementError::InsufficientSpace); }
        Ok(ScreenRect { left: left.try_into().map_err(|_| PlacementError::InvalidGeometry)?,
            top: top.try_into().map_err(|_| PlacementError::InvalidGeometry)?,
            right: (left + w).try_into().map_err(|_| PlacementError::InvalidGeometry)?,
            bottom: (top + h).try_into().map_err(|_| PlacementError::InvalidGeometry)? })
    };
    let target_width=content_width-gap-px(140);
    let target=rect(margin,px(84),target_width,px(40))?;
    let language=rect(i64::from(target.right)+gap,px(84),px(140),px(40))?;
    let footer=i64::from(height)-px(56);
    let details=rect(i64::from(width)-margin-px(80),footer-px(36),px(80),px(28))?;
    let information=[header.status,rect(margin,px(136),content_width,px(36))?,
        rect(margin,footer-px(32),content_width-px(92),px(20))?,target,
        rect(margin,px(184),content_width-px(100),px(20))?,
        rect(margin+px(12),px(214),content_width-px(24),px(44)+(i64::from(height)-px(440)))?];
    let vocabulary_label=rect(margin,i64::from(information[5].bottom)+px(18),content_width,px(20))?;
    let vocabulary=rect(margin+px(12),i64::from(vocabulary_label.bottom)+px(12),content_width-px(24),px(24))?;
    let stop=rect(margin,footer,px(80),px(40))?;
    let decline=stop; // Mutually exclusive: Ignora before capture, Stop while active.
    let ai_left=i64::from(width)-margin-px(172);
    let confirm=rect(ai_left-gap-px(136),footer,px(136),px(40))?;
    Ok(CallControlsRects { information, target, language, resize:header.resize,
        source_label:rect(margin,px(60),target_width,px(18))?,
        language_label:rect(i64::from(language.left),px(60),px(140),px(18))?,details,
        source_plane:rect(px(16),px(60),i64::from(width)-px(32),px(116))?,
        context_plane:rect(margin,px(208),content_width,i64::from(information[5].bottom)+px(6)-px(208))?,
        vocabulary_label,vocabulary,
        vocabulary_plane:rect(margin,i64::from(vocabulary.top)-px(8),content_width,vocabulary.height()as i64+px(16))?,
        import:rect(i64::from(width)-margin-px(80),px(180),px(80),px(28))?,
        buttons:[confirm,rect(ai_left,footer,i64::from(width)-margin-ai_left,px(40))?,decline,stop] })
}

/// A reader who scrolled into the history keeps their position during updates.
pub fn scroll_is_at_end(min: i32, max: i32, page: u32, position: i32) -> bool {
    i64::from(position) >= (i64::from(max) - i64::from(page.saturating_sub(1))).max(i64::from(min))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn monitor(device: &str, primary: bool) -> Monitor {
        Monitor { device: device.into(), primary, work: ScreenRect { left: -1920, top: -120, right: 0, bottom: 960 } }
    }
    #[test]
    fn secondary_selection_never_falls_back_to_primary_or_another_device() {
        let primary = monitor("primary", true);
        assert_eq!(select_secondary(&[primary.clone()], None), Err(PlacementError::MissingSecondary));
        let displays = [primary, monitor("left", false), monitor("right", false)];
        assert_eq!(select_secondary(&displays, None), Err(PlacementError::ChooseSecondary));
        assert_eq!(select_secondary(&displays, Some("primary")), Err(PlacementError::MissingSecondary));
        assert_eq!(select_secondary(&displays, Some("unplugged")), Err(PlacementError::MissingSecondary));
        assert_eq!(select_secondary(&displays, Some("left")).unwrap().device, "left");
        assert_eq!(select_secondary(&displays[..2], None).unwrap().device, "left");
    }
    #[test]
    fn corners_fit_negative_and_above_primary_coordinates_without_overlap() {
        for work in [
            ScreenRect { left: -1920, top: 40, right: 0, bottom: 1080 },
            ScreenRect { left: 0, top: -1440, right: 2560, bottom: -40 },
            ScreenRect { left: -1080, top: -2000, right: 0, bottom: -80 },
        ] {
            for dpi in [96, 120, 144] {
                let layout = overlay_rects(work, dpi, true, true).unwrap();
                let left = layout.dashboard.unwrap(); let right = layout.call.unwrap();
                assert!(left.left >= work.left && right.right <= work.right);
                assert!(left.right < right.left);
                assert!(left.top >= work.top && right.top == left.top);
                assert!(left.bottom <= work.bottom && right.bottom <= work.bottom);
            }
        }
    }
    #[test]
    fn disabled_and_single_panels_do_not_reserve_the_other_panel() {
        let invalid = ScreenRect { left: 5, top: 4, right: -8, bottom: -9 };
        assert_eq!(overlay_rects(invalid, 0, false, false).unwrap(), OverlayRects { dashboard: None, call: None });
        let narrow = ScreenRect { left: -380, top: 0, right: 0, bottom: 1000 };
        assert!(overlay_rects(narrow, 96, true, false).unwrap().call.is_none());
        assert!(overlay_rects(narrow, 96, false, true).unwrap().dashboard.is_none());
        assert_eq!(overlay_rects(narrow, 96, true, true), Err(PlacementError::InsufficientSpace));
    }
    #[test]
    fn invalid_dpi_small_workspaces_and_extreme_arithmetic_fail_closed() {
        let work = ScreenRect { left: 0, top: 0, right: 1920, bottom: 1080 };
        assert_eq!(overlay_rects(work, 0, true, true), Err(PlacementError::InvalidGeometry));
        assert_eq!(overlay_rects(ScreenRect { bottom: 300, ..work }, 96, true, true), Err(PlacementError::InsufficientSpace));
        assert_eq!(overlay_rects(ScreenRect { right: -1, ..work }, 96, true, true), Err(PlacementError::InvalidGeometry));
        assert!(overlay_rects(work, u32::MAX, true, true).is_err());
        let huge = ScreenRect { left: i32::MIN, top: i32::MIN, right: i32::MAX, bottom: i32::MAX };
        let layout = overlay_rects(huge, 192, true, true).unwrap();
        assert!(layout.dashboard.unwrap().width() > 0 && layout.call.unwrap().height() > 0);
    }
    #[test]
    fn portrait_secondary_panels_reserve_the_owned_notch_band_at_each_dpi() {
        let work = ScreenRect { left: -1080, top: 0, right: 0, bottom: 1920 };
        let main = ScreenRect { left: -860, top: 0, right: -220, bottom: 190 };
        let available = work_below_main(work, main).unwrap();
        for dpi in [96, 120, 144] {
            let layout = overlay_rects(available, dpi, true, true).unwrap();
            let dashboard = layout.dashboard.unwrap(); let call = layout.call.unwrap();
            let gap = (16 * i64::from(dpi) + 48) / 96;
            assert_eq!(i64::from(dashboard.top), i64::from(main.bottom) + gap);
            assert_eq!(call.top, dashboard.top);
            assert!(dashboard.right < call.left);
            assert!(dashboard.left >= work.left && call.right <= work.right);
            assert!(dashboard.bottom <= work.bottom && call.bottom <= work.bottom);
        }
        // A hidden/clipped capsule has the same native rect and keeps the band.
        assert_eq!(work_below_main(work, main).unwrap(), available);
    }
    #[test]
    fn another_monitor_or_an_edge_touch_does_not_consume_the_top_band() {
        let work = ScreenRect { left: -1080, top: -1920, right: 0, bottom: 0 };
        for main in [
            ScreenRect { left: 0, top: -1920, right: 640, bottom: -1730 },
            ScreenRect { left: -860, top: 0, right: -220, bottom: 190 },
        ] {
            assert_eq!(work_below_main(work, main), Ok(work));
        }
        let main = ScreenRect { left: -860, top: -1920, right: -220, bottom: -1730 };
        let available = work_below_main(work, main).unwrap();
        let call = overlay_rects(available, 144, false, true).unwrap().call.unwrap();
        assert_eq!(call.top, -1730 + 24);
        assert!(call.bottom <= work.bottom);
    }
    #[test]
    fn reserving_the_notch_band_rejects_insufficient_or_invalid_geometry() {
        let work = ScreenRect { left: -1080, top: 0, right: 0, bottom: 600 };
        let main = ScreenRect { left: -860, top: 0, right: -220, bottom: 190 };
        let available = work_below_main(work, main).unwrap();
        assert!(overlay_rects(available,96,false,true).is_ok(),"The new reader fits below the notch");
        let too_short=ScreenRect{bottom:500,..work};
        assert_eq!(overlay_rects(work_below_main(too_short,main).unwrap(),96,false,true),Err(PlacementError::InsufficientSpace));
        assert_eq!(work_below_main(work, ScreenRect { bottom: 600, ..main }), Err(PlacementError::InsufficientSpace));
        assert_eq!(work_below_main(work, ScreenRect { bottom: 0, ..main }), Err(PlacementError::InvalidGeometry));
        let extreme = ScreenRect { left: i32::MIN, top: i32::MIN, right: i32::MAX, bottom: i32::MAX };
        assert!(work_below_main(extreme, ScreenRect { bottom: i32::MIN + 190, ..extreme }).is_ok());
    }
    #[test]
    fn compact_controls_keep_source_scope_context_and_consent_separate_at_each_dpi() {
        for dpi in [96, 120, 144, 192] {
            let px = |dip: i64| ((dip * i64::from(dpi) + 48) / 96) as i32;
            for (width,height) in [(px(520),px(440)),(px(560),px(440)),(px(640),px(900))] {
                let body = call_controls_rects(width, height, dpi).unwrap();
                for rect in body.information.into_iter().chain(body.buttons).chain([body.source_label,body.language_label,body.details,body.import,body.vocabulary_label,body.vocabulary]) {
                    assert!(rect.left>=px(24)&&rect.right<=width-px(24));
                    assert!(rect.bottom<=height-px(16));
                    assert!(rect.width()>0&&rect.height()>0);
                }
                assert_eq!(body.information[0],call_header_rects(width,dpi).unwrap().status);
                assert!(body.source_label.bottom<body.target.top);
                assert_eq!(body.source_label.top,body.language_label.top);
                assert_eq!(body.source_label.bottom,body.language_label.bottom);
                let label_gap=body.target.top-body.source_label.bottom;
                assert!((label_gap-px(6)).abs()<=1,"Fractional DPI rounding may differ by one physical pixel");
                assert_eq!(body.language.top-body.language_label.bottom,label_gap);
                assert_eq!(body.target.top,body.language.top);
                assert_eq!(body.target.bottom,body.information[3].bottom);
                assert!(body.target.right<body.language.left);
                assert!(body.language.bottom<body.information[1].top);
                assert!(body.source_plane.bottom<body.information[4].top);
                assert!(body.target.left>body.source_plane.left&&body.language.right<body.source_plane.right);
                assert!(body.information[1].bottom<body.source_plane.bottom);
                assert!(body.information[4].right<body.import.left);
                assert!(body.import.bottom<=body.information[5].top);
                assert!(body.information[5].height()>=px(40),"Two 16-DIP context rows need at least forty DIP");
                assert!(body.information[5].bottom<body.context_plane.bottom);
                assert!(body.context_plane.bottom<body.vocabulary_label.top);
                assert!(body.vocabulary_label.bottom<body.vocabulary_plane.top);
                assert!(body.vocabulary.top>body.vocabulary_plane.top&&body.vocabulary.bottom<body.vocabulary_plane.bottom);
                assert!(body.vocabulary_plane.bottom<body.details.top);
                assert!(body.context_plane.bottom<body.details.top,"Details must not cover the visible field outline");
                assert!(body.information[5].bottom<body.details.top);
                assert!(body.information[2].right<body.details.left);
                assert!(body.details.bottom<body.buttons[0].top);
                assert_eq!(body.buttons[3],body.buttons[2],"Stop and Ignora occupy the same state-dependent slot");
                assert!(body.buttons[2].right<body.buttons[0].left);
                assert!(body.buttons[0].right < body.buttons[1].left);
                assert!(body.buttons.iter().all(|r|r.top==body.buttons[0].top&&r.height()==px(40)));
                assert_eq!(body.target.height(),px(40));assert_eq!(body.target.left,body.context_plane.left);
                assert_eq!(body.target.left,body.vocabulary_plane.left);
                assert_eq!(body.vocabulary_plane.right,body.language.right);
                assert!(body.information[5].left>=body.context_plane.left+px(12));
                assert!(body.information[5].right<=body.context_plane.right-px(12));
            }
        }
        assert_eq!(call_controls_rects(519, 440, 96), Err(PlacementError::InsufficientSpace));
        assert_eq!(call_controls_rects(560, 439, 96), Err(PlacementError::InsufficientSpace));
        assert_eq!(call_controls_rects(300, 480, 0), Err(PlacementError::InvalidGeometry));
    }
    #[test]
    fn live_text_follows_only_a_view_already_at_the_end() {
        assert!(scroll_is_at_end(0, 0, 0, 0));
        assert!(scroll_is_at_end(0, 20, 30, 0));
        assert!(scroll_is_at_end(0, 100, 20, 81));
        assert!(!scroll_is_at_end(0, 100, 20, 80));
        assert!(!scroll_is_at_end(0, 100, 0, 99));
        assert!(scroll_is_at_end(i32::MIN, i32::MAX, u32::MAX, i32::MIN + 1));
        assert!(!scroll_is_at_end(i32::MIN, i32::MAX, u32::MAX, i32::MIN));
    }
    #[test]
    fn capsule_reader_fits_approved_footprint_and_keeps_actions_clear_at_each_dpi(){
        for dpi in [96,120,144,192]{
            let px=|dip:i64|((dip*i64::from(dpi)+48)/96)as i32;
            for (width,height) in [(px(300)-2,px(320)),(px(560),px(360)),(px(640),px(900))]{
                let reader=call_reader_rects(width,height,dpi).unwrap();let header=call_reader_header_rects(width,dpi).unwrap();
                assert!(reader.status.bottom<reader.labels[1].top);
                assert!(reader.editors[1].bottom<reader.labels[0].top);
                assert!(reader.labels[1].bottom<reader.editors[1].top);
                assert!(reader.labels[0].bottom<reader.editors[0].top);
                assert!(reader.editors[0].bottom<reader.buttons[1].top);
                assert!(reader.answer_toggle.left>reader.labels[1].right);
                assert!(reader.answer_toggle.bottom<reader.editors[1].top);
                assert!(reader.buttons[2].right<reader.buttons[1].left);
                assert!(reader.buttons[1].width()>=px(140));
                assert!(reader.buttons[2].bottom<=height-px(16));
                assert_eq!(reader.buttons[0],header.resize);
                assert!(header.status.right<=header.language.left);
                assert!(header.language.right<header.controls.left);
                assert!(header.controls.right<header.resize.left&&header.resize.right<header.close.left);
                for editor in reader.editors{assert!(editor.left>=px(24)&&editor.right<=width-px(24));}
                assert_eq!(reader.editors[0].left,reader.editors[1].left);
                assert_eq!(reader.editors[0].right,reader.editors[1].right);
                assert_eq!(reader.separator.left,reader.editors[1].left);
                assert_eq!(reader.separator.right,reader.editors[1].right);
                assert!(reader.editors[1].bottom<reader.separator.top&&reader.separator.bottom<reader.labels[0].top);
                assert_eq!(reader.separator.height(),1,"The separator remains one physical pixel at every DPI");
                assert_eq!(reader.buttons[1].height(),px(36));
                assert!(reader.editors[0].height()>=px(42),"Minimum readers retain room for two complete transcript rows");
            }
        }
        assert!(call_reader_rects(180,360,96).is_err());
        assert!(call_reader_rects(560,240,96).is_err());
        assert!(call_header_rects(560,u32::MAX).is_err());
        assert!(call_reader_rects(560,360,0).is_err());
    }
    #[test]
    fn compact_controls_retain_reader_size_and_only_widen_a_narrow_reader(){
        use crate::call_panel_size::SizeDip;
        let reader=SizeDip::COMPACT;assert_eq!(reader,SizeDip{width:560,height:360});
        let sheet=call_display_size(reader,true);assert_eq!(sheet,SizeDip{width:560,height:440});
        assert!(call_reader_rects(reader.width,reader.height,96).is_ok());
        assert!(call_controls_rects(sheet.width,sheet.height,96).is_ok());
        assert_eq!(call_display_size(reader,false),reader);
        let narrow=SizeDip{width:300,height:320};
        assert_eq!(call_display_size(narrow,true),SizeDip{width:520,height:440});
        assert_eq!(call_display_size(narrow,false),narrow);
        assert_eq!(call_display_size(SizeDip::EXPANDED,true),SizeDip::EXPANDED);
    }
    #[test]
    fn flat_reader_aligns_both_texts_without_changing_the_capsule_footprint(){
        let reader=call_reader_rects(560,360,96).unwrap();
        assert_eq!((reader.labels[0].left,reader.labels[0].top),(24,226));
        assert_eq!((reader.editors[0].left,reader.editors[0].top,reader.editors[0].bottom),(24,250,292));
        assert_eq!((reader.labels[1].left,reader.labels[1].top),(24,60));
        assert_eq!((reader.editors[1].left,reader.editors[1].top,reader.editors[1].bottom),(24,88,206));
        assert_eq!((reader.separator.left,reader.separator.top,reader.separator.right,reader.separator.bottom),(24,214,536,215));
        assert_eq!((reader.buttons[1].left,reader.buttons[1].top,reader.buttons[1].right,reader.buttons[1].bottom),(396,308,536,344));
        let header=call_reader_header_rects(560,96).unwrap();
        assert_eq!((header.status.left,header.language.left,header.language.width()),(168,250,50));
        assert_eq!((header.status.top,header.close.top,header.baseline),(8,8,28));
        assert_eq!(call_header_rects(560,96).unwrap(),header,"Reading and setup use the same header rhythm");
    }
    #[test]
    fn shared_header_slots_keep_baseline_and_navigation_separate_at_all_breakpoints(){
        for dpi in [96,120,144,192]{
            let px=|dip:i32|((i64::from(dip)*i64::from(dpi)+48)/96)as i32;
            for width in [300,420,520,560]{
                let header=call_header_rects(px(width),dpi).unwrap();
                assert_eq!(call_reader_header_rects(px(width),dpi).unwrap(),header);
                for slot in [header.status,header.language,header.controls,header.resize,header.close].into_iter().chain(header.title){
                    assert_eq!((slot.top,slot.bottom),(px(8),px(40)));
                    assert!(slot.top<header.baseline&&header.baseline<slot.bottom);
                    assert!(slot.left>=0&&slot.right<=px(width));
                }
                assert!(header.status.right<=header.language.left);
                assert!(header.language.right<header.controls.left);
                assert!(header.controls.right<header.resize.left&&header.resize.right<header.close.left);
                if let Some(title)=header.title{assert!(title.right<header.status.left);}
            }
        }
    }
    #[test]
    fn enlarged_call_reflows_dashboard_and_keeps_top_right_anchor_at_each_dpi() {
        use crate::call_panel_size::SizeDip;
        let work = ScreenRect { left: -1080, top: 190, right: 0, bottom: 1920 };
        for dpi in [96, 120, 144] {
            let px = |dip: i64| ((dip * i64::from(dpi) + 48) / 96) as i32;
            let compact = overlay_rects_sized(work, dpi, true, true, SizeDip::COMPACT).unwrap();
            let wide = overlay_rects_sized(work, dpi, true, true, SizeDip::EXPANDED).unwrap();
            let dashboard = wide.dashboard.unwrap(); let call = wide.call.unwrap();
            assert_eq!(call.top, work.top + px(16));
            assert_eq!(call.right, work.right - px(16));
            assert_eq!(call.right, compact.call.unwrap().right);
            assert!(call.width() >= compact.call.unwrap().width());
            assert!(dashboard.width() >= px(320));
            assert!(dashboard.right + px(16) <= call.left);
            assert!(call.bottom <= work.bottom - px(16));
            // The same preference reapplied by the controller cannot snap back.
            assert_eq!(overlay_rects_sized(work, dpi, true, true, SizeDip::EXPANDED).unwrap(), wide);
            let maximum = overlay_rects_sized(work, dpi, true, true, SizeDip { width: 4096, height: 4096 }).unwrap();
            assert_eq!(maximum.call.unwrap().bottom, work.bottom - px(16));
            assert!(maximum.dashboard.unwrap().width() >= px(320));
        }
        let alone = overlay_rects_sized(work, 96, false, true, SizeDip::EXPANDED).unwrap().call.unwrap();
        assert_eq!(alone.width(), 640);
        let both = overlay_rects_sized(work, 96, true, true, SizeDip::EXPANDED).unwrap();
        assert_eq!(both.call.unwrap().width(), 640);
        assert_eq!(both.dashboard.unwrap().width(), 392);
        assert_eq!(overlay_rects_sized(work, 96, false, true, SizeDip { width: 299, height: 900 }), Err(PlacementError::InvalidGeometry));
    }
}
