//! Shared futuristic HUD theme: top-right & bottom-left snipped rectangles,
//! restrained cool-graphite neutral ramp, single cyan-teal accent, and brush cache.

use std::collections::HashMap;
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D_POINT_2F, D2D_RECT_F,
    D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Factory, ID2D1PathGeometry, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_SMALL, D2D1_ELLIPSE, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};

// =============================================================================
// Theme Palettes: Amber Navy (#0E1733 & #F98603) and Monochrome (Black & White)
// =============================================================================

pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

pub const fn with_alpha(c: D2D1_COLOR_F, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiThemeKind {
    AmberNavy,
    Mono,
}

impl UiThemeKind {
    pub fn from_config(raw: &str) -> Self {
        if raw.eq_ignore_ascii_case("mono") {
            Self::Mono
        } else {
            Self::AmberNavy
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::AmberNavy => "amber_navy",
            Self::Mono => "mono",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::AmberNavy => Self::Mono,
            Self::Mono => Self::AmberNavy,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub bg_canvas: D2D1_COLOR_F,
    pub bg_surface: D2D1_COLOR_F,
    pub bg_control: D2D1_COLOR_F,
    pub bg_control_hover: D2D1_COLOR_F,
    pub bg_input: D2D1_COLOR_F,
    pub bg_active_tint: D2D1_COLOR_F,
    pub bg_active_hover: D2D1_COLOR_F,
    pub bg_disabled: D2D1_COLOR_F,
    pub bg_track: D2D1_COLOR_F,

    pub border_subtle: D2D1_COLOR_F,
    pub border_control: D2D1_COLOR_F,
    pub border_hover: D2D1_COLOR_F,

    pub text_primary: D2D1_COLOR_F,
    pub text_secondary: D2D1_COLOR_F,
    pub text_muted: D2D1_COLOR_F,
    pub text_on_accent: D2D1_COLOR_F,

    pub accent: D2D1_COLOR_F,
    pub accent_text: D2D1_COLOR_F,
    pub accent_border: D2D1_COLOR_F,
    pub accent_dim: D2D1_COLOR_F,

    pub semantic_positive: D2D1_COLOR_F,
    pub semantic_alert: D2D1_COLOR_F,
    pub semantic_alert_fill: D2D1_COLOR_F,
    pub semantic_pending: D2D1_COLOR_F,

    pub edit_bg_colorref: u32,
    pub edit_text_colorref: u32,
}

/// Primary theme: #0E1733 deep midnight navy + #F98603 amber accent.
pub const AMBER_NAVY_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgba(0.055, 0.090, 0.200, 1.0),       // #0E1733
    bg_surface: rgba(0.075, 0.122, 0.259, 1.0),      // #131F42
    bg_control: rgba(0.102, 0.161, 0.329, 1.0),      // #1A2954
    bg_control_hover: rgba(0.137, 0.208, 0.412, 1.0), // #233569
    bg_input: rgba(0.035, 0.063, 0.141, 1.0),        // #091024
    bg_active_tint: rgba(0.220, 0.165, 0.140, 1.0),  // warm amber-tinted dark slate
    bg_active_hover: rgba(0.282, 0.208, 0.157, 1.0),
    bg_disabled: rgba(0.063, 0.102, 0.220, 1.0),     // #101A38
    bg_track: rgba(0.114, 0.173, 0.349, 1.0),        // #1D2C59

    border_subtle: rgba(0.945, 0.953, 0.973, 0.10),
    border_control: rgba(0.945, 0.953, 0.973, 0.16),
    border_hover: rgba(0.976, 0.525, 0.012, 0.48),

    text_primary: rgba(0.945, 0.953, 0.973, 1.0),    // #F1F3F8
    text_secondary: rgba(0.706, 0.749, 0.831, 1.0),  // #B4BFD4
    text_muted: rgba(0.510, 0.569, 0.690, 1.0),      // #8291B0
    text_on_accent: rgba(0.055, 0.090, 0.200, 1.0),  // #0E1733

    accent: rgba(0.976, 0.525, 0.012, 1.0),          // #F98603
    accent_text: rgba(1.000, 0.643, 0.235, 1.0),     // #FFA43C
    accent_border: rgba(0.976, 0.525, 0.012, 0.80),
    accent_dim: rgba(0.976, 0.525, 0.012, 0.36),

    semantic_positive: rgba(0.282, 0.733, 0.510, 1.0),
    semantic_alert: rgba(0.878, 0.310, 0.325, 1.0),
    semantic_alert_fill: rgba(0.540, 0.160, 0.190, 1.0),
    semantic_pending: rgba(0.976, 0.525, 0.012, 1.0), // #F98603

    edit_bg_colorref: 0x00241009,   // #091024 (BBGGRR)
    edit_text_colorref: 0x00F8F3F1, // #F1F3F8
};

/// Alternate theme: crisp monochrome black & white.
pub const MONO_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgba(0.039, 0.039, 0.039, 1.0),       // #0A0A0A
    bg_surface: rgba(0.075, 0.075, 0.075, 1.0),      // #131313
    bg_control: rgba(0.114, 0.114, 0.114, 1.0),      // #1D1D1D
    bg_control_hover: rgba(0.165, 0.165, 0.165, 1.0), // #2A2A2A
    bg_input: rgba(0.024, 0.024, 0.024, 1.0),        // #060606
    bg_active_tint: rgba(0.180, 0.180, 0.180, 1.0),  // #2E2E2E
    bg_active_hover: rgba(0.224, 0.224, 0.224, 1.0), // #393939
    bg_disabled: rgba(0.067, 0.067, 0.067, 1.0),     // #111111
    bg_track: rgba(0.145, 0.145, 0.145, 1.0),        // #252525

    border_subtle: rgba(1.0, 1.0, 1.0, 0.10),
    border_control: rgba(1.0, 1.0, 1.0, 0.18),
    border_hover: rgba(1.0, 1.0, 1.0, 0.42),

    text_primary: rgba(0.961, 0.961, 0.961, 1.0),    // #F5F5F5
    text_secondary: rgba(0.722, 0.722, 0.722, 1.0),  // #B8B8B8
    text_muted: rgba(0.502, 0.502, 0.502, 1.0),      // #808080
    text_on_accent: rgba(0.039, 0.039, 0.039, 1.0),  // #0A0A0A

    accent: rgba(0.949, 0.949, 0.949, 1.0),          // #F2F2F2
    accent_text: rgba(1.000, 1.000, 1.000, 1.0),     // #FFFFFF
    accent_border: rgba(1.000, 1.000, 1.000, 0.76),
    accent_dim: rgba(1.000, 1.000, 1.000, 0.30),

    semantic_positive: rgba(0.902, 0.902, 0.902, 1.0),
    semantic_alert: rgba(0.878, 0.878, 0.878, 1.0),
    semantic_alert_fill: rgba(0.240, 0.240, 0.240, 1.0),
    semantic_pending: rgba(0.840, 0.840, 0.840, 1.0),

    edit_bg_colorref: 0x00060606,   // #060606 (BBGGRR)
    edit_text_colorref: 0x00F5F5F5, // #F5F5F5
};

pub fn theme_palette(raw: &str) -> &'static ThemePalette {
    match UiThemeKind::from_config(raw) {
        UiThemeKind::AmberNavy => &AMBER_NAVY_PALETTE,
        UiThemeKind::Mono => &MONO_PALETTE,
    }
}

/// Simple split-diagonal snipped swatch icon representing the active UI theme.
pub unsafe fn draw_theme_toggle_icon(
    rt: &ID2D1RenderTarget,
    factory: &ID2D1Factory,
    brushes: &mut BrushCache,
    cx: f32,
    cy: f32,
    half: f32,
    palette: &ThemePalette,
) -> Result<()> {
    let rect = D2D_RECT_F {
        left: cx - half,
        top: cy - half,
        right: cx + half,
        bottom: cy + half,
    };
    let cut = (half * 0.42).max(2.0);
    // Base fill: theme canvas color
    draw_snipped_box(
        rt,
        factory,
        brushes,
        rect,
        cut,
        Some(palette.bg_canvas),
        Some((palette.border_hover, 1.1)),
    )?;
    // Bottom-right diagonal triangle filled with the theme accent
    let pts = [
        D2D_POINT_2F { x: rect.left + cut, y: rect.bottom },
        D2D_POINT_2F { x: rect.right, y: rect.top + cut },
        D2D_POINT_2F { x: rect.right, y: rect.bottom },
    ];
    let tri = factory.CreatePathGeometry()?;
    let sink = tri.Open()?;
    sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
    sink.AddLines(&pts[1..]);
    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    sink.Close()?;
    let accent_b = brushes.get(rt, palette.accent)?;
    rt.FillGeometry(&tri, &accent_b, None);
    Ok(())
}

// =============================================================================
// Brush Cache (reuses COM ID2D1SolidColorBrush instances across frames)
// =============================================================================

#[inline]
fn color_key(c: D2D1_COLOR_F) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

pub struct BrushCache {
    brushes: HashMap<[u8; 4], ID2D1SolidColorBrush>,
}

impl BrushCache {
    pub fn new() -> Self {
        Self {
            brushes: HashMap::with_capacity(24),
        }
    }

    pub fn clear(&mut self) {
        self.brushes.clear();
    }

    /// Retrieve or create a solid-color brush bound to `rt`.
    pub unsafe fn get(
        &mut self,
        rt: &ID2D1RenderTarget,
        color: D2D1_COLOR_F,
    ) -> Result<ID2D1SolidColorBrush> {
        let key = color_key(color);
        if let Some(existing) = self.brushes.get(&key) {
            return Ok(existing.clone());
        }
        let brush = rt.CreateSolidColorBrush(&color, None)?;
        self.brushes.insert(key, brush.clone());
        Ok(brush)
    }
}

// =============================================================================
// Snipped Rectangle Geometry (Top-Right & Bottom-Left Chamfered Corners)
// =============================================================================

/// Compute the 6 vertices (clockwise) of a rectangle with top-right and
/// bottom-left corners snipped at 45°, keeping top-left and bottom-right sharp.
pub fn snipped_rect_points(rect: D2D_RECT_F, cut: f32) -> [D2D_POINT_2F; 6] {
    let w = (rect.right - rect.left).max(0.0);
    let h = (rect.bottom - rect.top).max(0.0);
    let c = cut.max(0.0).min(w * 0.5).min(h * 0.5);
    [
        D2D_POINT_2F { x: rect.left, y: rect.top },            // TL sharp
        D2D_POINT_2F { x: rect.right - c, y: rect.top },       // TR snip start
        D2D_POINT_2F { x: rect.right, y: rect.top + c },       // TR snip end
        D2D_POINT_2F { x: rect.right, y: rect.bottom },        // BR sharp
        D2D_POINT_2F { x: rect.left + c, y: rect.bottom },     // BL snip start
        D2D_POINT_2F { x: rect.left, y: rect.bottom - c },     // BL snip end
    ]
}

/// Create a closed Direct2D path geometry for a top-right / bottom-left snipped rectangle.
pub unsafe fn create_snipped_geometry(
    factory: &ID2D1Factory,
    rect: D2D_RECT_F,
    cut: f32,
) -> Result<ID2D1PathGeometry> {
    let pts = snipped_rect_points(rect, cut);
    let geo = factory.CreatePathGeometry()?;
    let sink = geo.Open()?;
    sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
    sink.AddLines(&pts[1..]);
    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    sink.Close()?;
    Ok(geo)
}

#[inline]
pub fn inset_rect(rect: D2D_RECT_F, pad: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: rect.left + pad,
        top: rect.top + pad,
        right: rect.right - pad,
        bottom: rect.bottom - pad,
    }
}

/// Fill and optionally outline a top-right / bottom-left snipped rectangle.
pub unsafe fn draw_snipped_box(
    rt: &ID2D1RenderTarget,
    factory: &ID2D1Factory,
    brushes: &mut BrushCache,
    rect: D2D_RECT_F,
    cut: f32,
    fill: Option<D2D1_COLOR_F>,
    border: Option<(D2D1_COLOR_F, f32)>,
) -> Result<()> {
    let geo = create_snipped_geometry(factory, rect, cut)?;
    if let Some(col) = fill {
        let b = brushes.get(rt, col)?;
        rt.FillGeometry(&geo, &b, None);
    }
    if let Some((col, stroke_w)) = border {
        let b = brushes.get(rt, col)?;
        rt.DrawGeometry(&geo, &b, stroke_w, None);
    }
    Ok(())
}

/// Signature HUD detail: short chamfer accent ticks on the snipped corners.
pub unsafe fn draw_chamfer_ticks(
    rt: &ID2D1RenderTarget,
    brushes: &mut BrushCache,
    rect: D2D_RECT_F,
    cut: f32,
    color: D2D1_COLOR_F,
    stroke_w: f32,
) -> Result<()> {
    let pts = snipped_rect_points(rect, cut);
    let b = brushes.get(rt, color)?;
    rt.DrawLine(pts[1], pts[2], &b, stroke_w, None);
    rt.DrawLine(pts[4], pts[5], &b, stroke_w, None);
    Ok(())
}

/// Render a futuristic snipped-rectangle horizontal slider bar (no circular thumb dot).
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_snipped_slider(
    rt: &ID2D1RenderTarget,
    factory: &ID2D1Factory,
    brushes: &mut BrushCache,
    rect: D2D_RECT_F,
    frac: f32,
    track_col: D2D1_COLOR_F,
    track_border: Option<D2D1_COLOR_F>,
    fill_col: D2D1_COLOR_F,
) -> Result<()> {
    let h = (rect.bottom - rect.top).max(1.0);
    let w = (rect.right - rect.left).max(1.0);
    let cut = (h * 0.52).clamp(2.0, 5.0);

    draw_snipped_box(
        rt,
        factory,
        brushes,
        rect,
        cut,
        Some(track_col),
        track_border.map(|c| (c, 1.0)),
    )?;

    let clamped = frac.clamp(0.0, 1.0);
    if clamped > 0.005 {
        let fill_w = (w * clamped).max(cut * 1.6).min(w);
        let fill_rect = D2D_RECT_F {
            left: rect.left,
            top: rect.top,
            right: rect.left + fill_w,
            bottom: rect.bottom,
        };
        draw_snipped_box(rt, factory, brushes, fill_rect, cut, Some(fill_col), None)?;
    }
    Ok(())
}

/// Crisp triangular flyout indicator in the bottom-right corner of a button.
pub unsafe fn draw_corner_caret(
    rt: &ID2D1RenderTarget,
    factory: &ID2D1Factory,
    brushes: &mut BrushCache,
    right: f32,
    bottom: f32,
    size: f32,
    color: D2D1_COLOR_F,
) -> Result<()> {
    let pts = [
        D2D_POINT_2F { x: right - size, y: bottom },
        D2D_POINT_2F { x: right, y: bottom - size },
        D2D_POINT_2F { x: right, y: bottom },
    ];
    let geo = factory.CreatePathGeometry()?;
    let sink = geo.Open()?;
    sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
    sink.AddLines(&pts[1..]);
    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    sink.Close()?;
    let b = brushes.get(rt, color)?;
    rt.FillGeometry(&geo, &b, None);
    Ok(())
}

/// Flat split diagonal black/white circle for Invert (zero gradients).
pub unsafe fn draw_invert_symbol(
    rt: &ID2D1RenderTarget,
    factory: &ID2D1Factory,
    brushes: &mut BrushCache,
    cx: f32,
    cy: f32,
    radius: f32,
    alpha: f32,
) -> Result<()> {
    let base_ellipse = D2D1_ELLIPSE {
        point: D2D_POINT_2F { x: cx, y: cy },
        radiusX: radius,
        radiusY: radius,
    };
    let dark_brush = brushes.get(rt, rgba(0.06, 0.07, 0.09, alpha))?;
    rt.FillEllipse(&base_ellipse, &dark_brush);

    let diag = radius * std::f32::consts::FRAC_1_SQRT_2;
    let p_start = D2D_POINT_2F { x: cx - diag, y: cy + diag };
    let p_end = D2D_POINT_2F { x: cx + diag, y: cy - diag };

    if let Ok(path) = factory.CreatePathGeometry() {
        if let Ok(sink) = path.Open() {
            sink.BeginFigure(p_start, D2D1_FIGURE_BEGIN_FILLED);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p_end,
                size: D2D_SIZE_F { width: radius, height: radius },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            let _ = sink.Close();
            let light_brush = brushes.get(rt, rgba(0.95, 0.96, 0.98, alpha))?;
            rt.FillGeometry(&path, &light_brush, None);
        }
    }

    let rim_brush = brushes.get(rt, rgba(0.75, 0.80, 0.88, 0.80 * alpha))?;
    rt.DrawEllipse(&base_ellipse, &rim_brush, 1.0, None);
    Ok(())
}

/// Minimal geometric checkmark vector for status indicators (no unicode glyphs).
pub unsafe fn draw_check_mark(
    rt: &ID2D1RenderTarget,
    brushes: &mut BrushCache,
    cx: f32,
    cy: f32,
    color: D2D1_COLOR_F,
    stroke_style: Option<&ID2D1StrokeStyle>,
) -> Result<()> {
    let b = brushes.get(rt, color)?;
    rt.DrawLine(
        D2D_POINT_2F { x: cx - 4.0, y: cy + 0.2 },
        D2D_POINT_2F { x: cx - 1.2, y: cy + 3.0 },
        &b,
        1.5,
        stroke_style,
    );
    rt.DrawLine(
        D2D_POINT_2F { x: cx - 1.2, y: cy + 3.0 },
        D2D_POINT_2F { x: cx + 4.2, y: cy - 3.0 },
        &b,
        1.5,
        stroke_style,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snipped_rect_points_tr_bl_chamfers() {
        let r = D2D_RECT_F {
            left: 10.0,
            top: 20.0,
            right: 110.0,
            bottom: 60.0,
        };
        let pts = snipped_rect_points(r, 8.0);
        // Top-left and bottom-right stay sharp 90° corners
        assert_eq!((pts[0].x, pts[0].y), (10.0, 20.0));
        assert_eq!((pts[3].x, pts[3].y), (110.0, 60.0));
        // Top-right corner is snipped by 8px
        assert_eq!((pts[1].x, pts[1].y), (102.0, 20.0));
        assert_eq!((pts[2].x, pts[2].y), (110.0, 28.0));
        // Bottom-left corner is snipped by 8px
        assert_eq!((pts[4].x, pts[4].y), (18.0, 60.0));
        assert_eq!((pts[5].x, pts[5].y), (10.0, 52.0));
    }

    #[test]
    fn test_snipped_rect_clamps_excess_cut() {
        let r = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: 12.0,
            bottom: 6.0,
        };
        let pts = snipped_rect_points(r, 20.0);
        // Clamped to half height = 3.0
        assert_eq!((pts[1].x, pts[1].y), (9.0, 0.0));
        assert_eq!((pts[2].x, pts[2].y), (12.0, 3.0));
        assert_eq!((pts[4].x, pts[4].y), (3.0, 6.0));
        assert_eq!((pts[5].x, pts[5].y), (0.0, 3.0));
    }

    #[test]
    fn test_ui_theme_kind_toggle_and_hex_palette() {
        assert_eq!(UiThemeKind::from_config("amber_navy"), UiThemeKind::AmberNavy);
        assert_eq!(UiThemeKind::from_config("mono"), UiThemeKind::Mono);
        assert_eq!(UiThemeKind::from_config("unknown"), UiThemeKind::AmberNavy);
        assert_eq!(UiThemeKind::AmberNavy.toggled(), UiThemeKind::Mono);
        assert_eq!(UiThemeKind::Mono.toggled(), UiThemeKind::AmberNavy);

        let pal = theme_palette("amber_navy");
        assert_eq!((pal.bg_canvas.r * 255.0).round() as u8, 0x0E);
        assert_eq!((pal.bg_canvas.g * 255.0).round() as u8, 0x17);
        assert_eq!((pal.bg_canvas.b * 255.0).round() as u8, 0x33);
        assert_eq!((pal.accent.r * 255.0).round() as u8, 0xF9);
        assert_eq!((pal.accent.g * 255.0).round() as u8, 0x86);
        assert_eq!((pal.accent.b * 255.0).round() as u8, 0x03);
    }
}
