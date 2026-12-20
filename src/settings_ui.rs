use crate::color_names::{get_color_name, get_hex_string};
use crate::config::AppConfig;
use crate::renderer::enumerate_monitors;
use crate::ui_theme::{self, BrushCache};

use std::sync::{Arc, Mutex};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

static mut SETTINGS_INSTANCE: Option<Box<SettingsWindow>> = None;

#[repr(C)]
#[allow(non_snake_case, clippy::upper_case_acronyms)]
pub struct CHOOSECOLORW {
    pub lStructSize: u32,
    pub hwndOwner: HWND,
    pub hInstance: HWND,
    pub rgbResult: COLORREF,
    pub lpCustColors: *mut COLORREF,
    pub Flags: u32,
    pub lCustData: isize,
    pub lpfnHook: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> usize>,
    pub lpTemplateName: PCWSTR,
}

pub const CC_RGBINIT: u32 = 0x00000001;
pub const CC_FULLOPEN: u32 = 0x00000002;
pub const CC_ANYCOLOR: u32 = 0x00000100;

#[link(name = "comdlg32")]
extern "system" {
    pub fn ChooseColorW(lpcc: *mut CHOOSECOLORW) -> BOOL;
}

static mut CUSTOM_COLORS: [COLORREF; 16] = [COLORREF(0x00FFFFFF); 16];

pub fn open_system_color_picker(hwnd_parent: HWND, initial_rgb: [f32; 3]) -> Option<[f32; 3]> {
    let r_u8 = (initial_rgb[0] * 255.0).round().clamp(0.0, 255.0) as u32;
    let g_u8 = (initial_rgb[1] * 255.0).round().clamp(0.0, 255.0) as u32;
    let b_u8 = (initial_rgb[2] * 255.0).round().clamp(0.0, 255.0) as u32;
    let initial_colorref = COLORREF(r_u8 | (g_u8 << 8) | (b_u8 << 16));

    unsafe {
        let mut cc = CHOOSECOLORW {
            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: hwnd_parent,
            hInstance: HWND::default(),
            rgbResult: initial_colorref,
            lpCustColors: std::ptr::addr_of_mut!(CUSTOM_COLORS) as *mut COLORREF,
            Flags: CC_RGBINIT | CC_FULLOPEN | CC_ANYCOLOR,
            lCustData: 0,
            lpfnHook: None,
            lpTemplateName: PCWSTR::null(),
        };

        if ChooseColorW(&mut cc).as_bool() {
            let res = cc.rgbResult.0;
            let r = (res & 0xFF) as f32 / 255.0;
            let g = ((res >> 8) & 0xFF) as f32 / 255.0;
            let b = ((res >> 16) & 0xFF) as f32 / 255.0;
            Some([r, g, b])
        } else {
            None
        }
    }
}

pub fn is_point_over_settings(pt: POINT) -> bool {
    unsafe {
        #[allow(static_mut_refs)]
        if let Some(ref s) = SETTINGS_INSTANCE {
            if IsWindowVisible(s.hwnd).as_bool() {
                let mut rect = RECT::default();
                if GetWindowRect(s.hwnd, &mut rect).is_ok() {
                    return (rect.left..=rect.right).contains(&pt.x)
                        && (rect.top..=rect.bottom).contains(&pt.y);
                }
            }
        }
        false
    }
}

pub fn ensure_settings_topmost() {
    unsafe {
        #[allow(static_mut_refs)]
        if let Some(ref s) = SETTINGS_INSTANCE {
            if IsWindowVisible(s.hwnd).as_bool() {
                let _ = SetWindowPos(
                    s.hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Highlighter,
    Laser,
    Annotation,
    Osd,
}

const ALL_TABS: [(SettingsTab, &str); 4] = [
    (SettingsTab::Highlighter, "Highlighter"),
    (SettingsTab::Laser, "Laser pointer"),
    (SettingsTab::Annotation, "Drawing & tools"),
    (SettingsTab::Osd, "Keystroke OSD"),
];

const FONT_FAMILIES: [&str; 5] = [
    "Segoe UI",
    "Arial",
    "Consolas",
    "Segoe Script",
    "Times New Roman",
];

const OSD_POSITIONS: [(&str, &str); 9] = [
    ("top_left", "Top left"),
    ("top_center", "Top center"),
    ("top_right", "Top right"),
    ("middle_left", "Mid left"),
    ("center", "Center"),
    ("middle_right", "Mid right"),
    ("bottom_left", "Bot left"),
    ("bottom_center", "Bot center"),
    ("bottom_right", "Bot right"),
];

const OSD_DEFAULT_BG_RGB: [f32; 3] = [0.08, 0.08, 0.10];

// Shared 4px-grid layout geometry
const PAD_X: f32 = 24.0;
const CARD_X: f32 = 24.0;
const CARD_W: f32 = 732.0;
const IX: f32 = 44.0; // CARD_X + 20
const CW: f32 = 692.0; // CARD_W - 40
const COL_W: f32 = 336.0;
const COL2_X: f32 = 400.0; // IX + COL_W + 20

const TAB_Y: f32 = 64.0;
const TAB_H: f32 = 36.0;
const TAB_W: f32 = 177.0;
const TAB_GAP: f32 = 8.0;

const CARD_CUT: f32 = 12.0;
const TAB_CUT: f32 = 8.0;
const BTN_CUT: f32 = 7.0;
const PILL_CUT: f32 = 6.0;
const SWATCH_CUT: f32 = 5.0;
const INPUT_CUT: f32 = 4.0;

const SLIDER_VAL_BOX_W: f32 = 56.0;
const SLIDER_UNIT_W: f32 = 24.0;
const SLIDER_TRACK_H: f32 = 7.0;

const CTRL_EDIT_EMOJI: usize = 1001;
const CTRL_EDIT_SLIDER: usize = 1002;
const EM_SETSEL_MSG: u32 = 0x00B1;
const EM_SETCUEBANNER_MSG: u32 = 0x1501;

const EMOJI_ROW_Y: f32 = 540.0;
const EMOJI_SLOT_SIZE: f32 = 32.0;
const EMOJI_SLOT_GAP: f32 = 6.0;
const EMOJI_EDIT_X: i32 = 396;
const EMOJI_EDIT_Y: i32 = 542;
const EMOJI_EDIT_W: i32 = 120;
const EMOJI_EDIT_H: i32 = 28;
const ADD_EMOJI_X: f32 = 524.0;
const ADD_EMOJI_W: f32 = 96.0;

const EMOJI_STYLE_Y: f32 = 590.0;
const EMOJI_STYLE_H: f32 = 30.0;
const EMOJI_STYLE_BTNS: [(EmojiStyleMode, &str, f32, f32); 3] = [
    (EmojiStyleMode::Color, "Color", 124.0, 84.0),
    (EmojiStyleMode::Flat, "Flat", 216.0, 84.0),
    (EmojiStyleMode::Outlined, "Outlined", 308.0, 92.0),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EmojiStyleMode {
    Color,
    Flat,
    Outlined,
}

impl EmojiStyleMode {
    fn from_config(emoji_style: &str, emoji_filled: bool) -> Self {
        if emoji_style == "color" {
            Self::Color
        } else if emoji_filled {
            Self::Flat
        } else {
            Self::Outlined
        }
    }

    fn to_config_pair(self) -> (&'static str, bool) {
        match self {
            Self::Color => ("color", true),
            Self::Flat => ("flat", true),
            Self::Outlined => ("flat", false),
        }
    }

    fn description(self, invert_color: bool) -> &'static str {
        match self {
            Self::Color => "Original multicolor glyphs",
            Self::Flat if invert_color => "Solid silhouette (invert active)",
            Self::Flat => "Solid tint in drawing color",
            Self::Outlined if invert_color => "Hollow outline (invert active)",
            Self::Outlined => "Hollow tint in drawing color",
        }
    }
}

const THEME_BTN_RECT: D2D_RECT_F = D2D_RECT_F { left: 576.0, top: 16.0, right: 608.0, bottom: 48.0 };
const RESET_RECT: D2D_RECT_F = D2D_RECT_F { left: 616.0, top: 16.0, right: 756.0, bottom: 48.0 };

#[derive(Clone, Copy)]
struct SliderSpec {
    label: &'static str,
    unit: &'static str,
    min: f32,
    max: f32,
    decimals: usize,
}

#[derive(Clone, Copy)]
struct SliderPlacement {
    id: usize,
    x: f32,
    y: f32,
    w: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HoverTarget {
    ThemeToggle,
    Reset,
    Cancel,
    Apply,
    Tab(SettingsTab),
    SliderValue(usize),
    SliderTrack(usize),
    Button(usize),
}

#[inline]
fn rect_contains(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    (r.left..=r.right).contains(&x) && (r.top..=r.bottom).contains(&y)
}

#[inline]
fn make_rect(left: f32, top: f32, width: f32, height: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

pub fn parse_slider_input(raw: &str, min: f32, max: f32) -> Option<f32> {
    let cleaned: String = raw
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+')
        .collect();
    let parsed = cleaned.parse::<f32>().ok()?;
    if !parsed.is_finite() {
        return None;
    }
    Some(parsed.clamp(min, max))
}

type EditWndProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

static mut OLD_EMOJI_EDIT_WNDPROC: WNDPROC = None;
static mut OLD_SLIDER_EDIT_WNDPROC: WNDPROC = None;

unsafe extern "system" fn emoji_edit_subclass_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_KEYDOWN && wparam.0 == VK_RETURN.0 as usize {
        #[allow(static_mut_refs)]
        if let Some(ref mut s) = SETTINGS_INSTANCE {
            s.add_emoji_from_input();
        }
        return LRESULT(0);
    }
    CallWindowProcW(OLD_EMOJI_EDIT_WNDPROC, hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn slider_edit_subclass_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_KEYDOWN {
        if wparam.0 == VK_RETURN.0 as usize || wparam.0 == VK_TAB.0 as usize {
            #[allow(static_mut_refs)]
            if let Some(ref mut s) = SETTINGS_INSTANCE {
                s.commit_slider_edit();
            }
            return LRESULT(0);
        }
        if wparam.0 == VK_ESCAPE.0 as usize {
            #[allow(static_mut_refs)]
            if let Some(ref mut s) = SETTINGS_INSTANCE {
                s.cancel_slider_edit();
            }
            return LRESULT(0);
        }
    }
    CallWindowProcW(OLD_SLIDER_EDIT_WNDPROC, hwnd, msg, wparam, lparam)
}

pub struct SettingsWindow {
    pub hwnd: HWND,
    pub hwnd_edit_emoji: HWND,
    pub hwnd_edit_slider: HWND,
    pub config: Arc<Mutex<AppConfig>>,
    pub on_change: Option<Box<dyn Fn() + Send + 'static>>,

    d2d_factory: ID2D1Factory,
    _dwrite_factory: IDWriteFactory,
    render_target: Option<ID2D1HwndRenderTarget>,
    brushes: BrushCache,
    round_stroke: Option<ID2D1StrokeStyle>,

    edit_bg_brush: HBRUSH,
    edit_bg_colorref: u32,
    edit_text_colorref: u32,
    hfont_ui: HFONT,
    hfont_emoji: HFONT,

    text_format_title: IDWriteTextFormat,
    text_format_heading: IDWriteTextFormat,
    text_format_body: IDWriteTextFormat,
    text_format_value: IDWriteTextFormat,
    text_format_small: IDWriteTextFormat,
    text_format_emoji: IDWriteTextFormat,
    text_format_center: IDWriteTextFormat,

    active_tab: SettingsTab,
    width: u32,
    height: u32,
    is_dragging_slider: Option<usize>,
    editing_slider_id: Option<usize>,
    hover_target: Option<HoverTarget>,
    cached_monitors: Vec<(String, String)>,

    pub saved_config: AppConfig,
    pub has_unapplied_changes: bool,
}

impl Drop for SettingsWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.edit_bg_brush.0.is_null() {
                let _ = DeleteObject(self.edit_bg_brush);
            }
            if !self.hfont_ui.0.is_null() {
                let _ = DeleteObject(self.hfont_ui);
            }
            if !self.hfont_emoji.0.is_null() {
                let _ = DeleteObject(self.hfont_emoji);
            }
        }
    }
}

impl SettingsWindow {
    pub fn open(
        config: Arc<Mutex<AppConfig>>,
        on_change: Option<Box<dyn Fn() + Send + 'static>>,
    ) -> Result<()> {
        unsafe {
            #[allow(static_mut_refs)]
            if let Some(ref mut instance) = SETTINGS_INSTANCE {
                if IsWindow(instance.hwnd).as_bool() {
                    instance.cancel_slider_edit();
                    instance.cached_monitors = Self::build_monitor_options();
                    if let Ok(c) = instance.config.lock() {
                        instance.saved_config = c.clone();
                    }
                    instance.sync_edit_brush();
                    instance.has_unapplied_changes = false;
                    instance.hover_target = None;
                    let _ = ShowWindow(instance.hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(instance.hwnd);
                    instance.update_tab_visibility();
                    let _ = InvalidateRect(instance.hwnd, None, FALSE);
                    let _ = UpdateWindow(instance.hwnd);
                    return Ok(());
                }
            }

            let hinst = GetModuleHandleW(None)?;
            let class_name = w!("ScreenToolsSettingsClass");
            let bg_brush = CreateSolidBrush(COLORREF(0x0033170E));
            let wnd_class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(settings_wndproc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default(),
                hbrBackground: bg_brush,
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassExW(&wnd_class);

            let width: i32 = 780;
            let primary_w = GetSystemMetrics(SM_CXSCREEN);
            let primary_h = GetSystemMetrics(SM_CYSCREEN);
            let height: i32 = 748.min((primary_h - 32).max(664));
            let x = (primary_w - width) / 2;
            let y = (primary_h - height) / 2;

            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST,
                class_name,
                w!("ScreenTools - Preferences"),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
                x,
                y,
                width,
                height,
                HWND::default(),
                HMENU::default(),
                hinst,
                None,
            )?;

            let hwnd_edit_emoji = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                EMOJI_EDIT_X,
                EMOJI_EDIT_Y,
                EMOJI_EDIT_W,
                EMOJI_EDIT_H,
                hwnd,
                HMENU(CTRL_EDIT_EMOJI as _),
                hinst,
                None,
            )?;

            let hfont_emoji = CreateFontW(
                18,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w!("Segoe UI Emoji"),
            );
            let _ = SendMessageW(hwnd_edit_emoji, WM_SETFONT, WPARAM(hfont_emoji.0 as usize), LPARAM(1));
            let _ = SendMessageW(
                hwnd_edit_emoji,
                EM_SETCUEBANNER_MSG,
                WPARAM(1),
                LPARAM(w!("Paste emoji").as_ptr() as _),
            );
            let prev_emoji_proc = SetWindowLongPtrW(
                hwnd_edit_emoji,
                GWLP_WNDPROC,
                emoji_edit_subclass_wndproc as *const () as usize as isize,
            );
            OLD_EMOJI_EDIT_WNDPROC = Some(std::mem::transmute::<isize, EditWndProc>(prev_emoji_proc));

            let hwnd_edit_slider = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WS_BORDER | WINDOW_STYLE((ES_AUTOHSCROLL | ES_RIGHT) as u32),
                0,
                0,
                SLIDER_VAL_BOX_W as i32,
                22,
                hwnd,
                HMENU(CTRL_EDIT_SLIDER as _),
                hinst,
                None,
            )?;

            let hfont_ui = CreateFontW(15, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI"));
            let _ = SendMessageW(hwnd_edit_slider, WM_SETFONT, WPARAM(hfont_ui.0 as usize), LPARAM(1));
            let prev_slider_proc = SetWindowLongPtrW(
                hwnd_edit_slider,
                GWLP_WNDPROC,
                slider_edit_subclass_wndproc as *const () as usize as isize,
            );
            OLD_SLIDER_EDIT_WNDPROC = Some(std::mem::transmute::<isize, EditWndProc>(prev_slider_proc));

            let saved_config = config.lock().map(|c| c.clone()).unwrap_or_default();
            let init_pal = ui_theme::theme_palette(&saved_config.ui_theme);
            let edit_bg_brush = CreateSolidBrush(COLORREF(init_pal.edit_bg_colorref));
            crate::tray::apply_theme_to_menu(hwnd);

            let d2d_factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

            let round_stroke = d2d_factory
                .CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        dashCap: D2D1_CAP_STYLE_ROUND,
                        lineJoin: D2D1_LINE_JOIN_ROUND,
                        miterLimit: 1.0,
                        dashStyle: D2D1_DASH_STYLE_SOLID,
                        dashOffset: 0.0,
                    },
                    None,
                )
                .ok();

            let text_format_title = dwrite_factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                18.0,
                w!("en-US"),
            )?;

            let text_format_heading = dwrite_factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                13.0,
                w!("en-US"),
            )?;

            let text_format_body = dwrite_factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                12.5,
                w!("en-US"),
            )?;

            let text_format_value = dwrite_factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                12.0,
                w!("en-US"),
            )?;
            let _ = text_format_value.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_TRAILING);
            let _ = text_format_value.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

            let text_format_small = dwrite_factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                11.5,
                w!("en-US"),
            )?;

            let text_format_emoji = dwrite_factory.CreateTextFormat(
                w!("Segoe UI Emoji"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                17.0,
                w!("en-US"),
            )?;
            let _ = text_format_emoji.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            let _ = text_format_emoji.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

            let text_format_center = dwrite_factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                12.5,
                w!("en-US"),
            )?;
            let _ = text_format_center.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            let _ = text_format_center.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

            let cached_monitors = Self::build_monitor_options();

            let mut win = Box::new(Self {
                hwnd,
                hwnd_edit_emoji,
                hwnd_edit_slider,
                config,
                on_change,
                d2d_factory,
                _dwrite_factory: dwrite_factory,
                render_target: None,
                brushes: BrushCache::new(),
                round_stroke,
                edit_bg_brush,
                edit_bg_colorref: init_pal.edit_bg_colorref,
                edit_text_colorref: init_pal.edit_text_colorref,
                hfont_ui,
                hfont_emoji,
                text_format_title,
                text_format_heading,
                text_format_body,
                text_format_value,
                text_format_small,
                text_format_emoji,
                text_format_center,
                active_tab: SettingsTab::Highlighter,
                width: width as u32,
                height: height as u32,
                is_dragging_slider: None,
                editing_slider_id: None,
                hover_target: None,
                cached_monitors,
                saved_config,
                has_unapplied_changes: false,
            });

            win.update_tab_visibility();
            win.create_render_target()?;
            SETTINGS_INSTANCE = Some(win);

            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            let _ = SetForegroundWindow(hwnd);
            let _ = UpdateWindow(hwnd);
        }
        Ok(())
    }

    fn create_render_target(&mut self) -> Result<()> {
        unsafe {
            let mut rc = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut rc);
            let w = (rc.right - rc.left).max(10) as u32;
            let h = (rc.bottom - rc.top).max(10) as u32;
            self.width = w;
            self.height = h;

            let props = D2D1_RENDER_TARGET_PROPERTIES::default();
            let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd: self.hwnd,
                pixelSize: D2D_SIZE_U { width: w, height: h },
                presentOptions: D2D1_PRESENT_OPTIONS_IMMEDIATELY,
            };

            let rt = self.d2d_factory.CreateHwndRenderTarget(&props, &hwnd_props)?;
            self.brushes.clear();
            self.render_target = Some(rt);
        }
        Ok(())
    }

    pub fn update_tab_visibility(&self) {
        unsafe {
            if self.active_tab == SettingsTab::Annotation {
                let _ = SetWindowPos(
                    self.hwnd_edit_emoji,
                    HWND::default(),
                    EMOJI_EDIT_X,
                    EMOJI_EDIT_Y,
                    EMOJI_EDIT_W,
                    EMOJI_EDIT_H,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                let _ = ShowWindow(self.hwnd_edit_emoji, SW_SHOW);
            } else {
                let _ = ShowWindow(self.hwnd_edit_emoji, SW_HIDE);
            }
        }
    }

    fn build_monitor_options() -> Vec<(String, String)> {
        let mut opts = vec![
            ("active".to_string(), "Active (cursor)".to_string()),
            ("primary".to_string(), "Primary display".to_string()),
        ];
        for m in enumerate_monitors().into_iter().take(4) {
            let w = m.work_rect.right - m.work_rect.left;
            let h = m.work_rect.bottom - m.work_rect.top;
            let tag = if m.is_primary { " *" } else { "" };
            opts.push((
                format!("monitor_{}", m.index),
                format!("Display {}{} ({}×{})", m.index + 1, tag, w, h),
            ));
        }
        opts
    }

    fn slider_spec(id: usize, cfg: &AppConfig) -> Option<SliderSpec> {
        let min_w = cfg.annotation.min_stroke_width.min(cfg.annotation.max_stroke_width - 1.0);
        let max_w = cfg.annotation.max_stroke_width.max(min_w + 1.0);
        match id {
            1 => Some(SliderSpec { label: "Size / diameter", unit: "px", min: 10.0, max: 100.0, decimals: 0 }),
            2 => Some(SliderSpec { label: "Edge softness", unit: "%", min: 0.0, max: 100.0, decimals: 0 }),
            3 => Some(SliderSpec { label: "Glow opacity", unit: "%", min: 10.0, max: 100.0, decimals: 0 }),

            10 => Some(SliderSpec { label: "Trail duration", unit: "ms", min: 200.0, max: 2000.0, decimals: 0 }),
            11 => Some(SliderSpec { label: "Dot radius", unit: "px", min: 3.0, max: 20.0, decimals: 1 }),

            20 => Some(SliderSpec { label: "Active stroke width", unit: "px", min: min_w, max: max_w, decimals: 1 }),
            21 => Some(SliderSpec { label: "Min stroke width", unit: "px", min: 0.5, max: 10.0, decimals: 1 }),
            22 => Some(SliderSpec { label: "Max stroke width", unit: "px", min: 15.0, max: 60.0, decimals: 1 }),
            23 => Some(SliderSpec { label: "Panel opacity", unit: "%", min: 40.0, max: 100.0, decimals: 0 }),
            24 => Some(SliderSpec { label: "Tool opacity", unit: "%", min: 5.0, max: 100.0, decimals: 0 }),
            25 => Some(SliderSpec { label: "Font size", unit: "pt", min: 12.0, max: 72.0, decimals: 0 }),
            26 => Some(SliderSpec { label: "Dashed hyphen width", unit: "px", min: 0.0, max: 10.0, decimals: 1 }),
            27 => Some(SliderSpec { label: "Brush edge softness", unit: "%", min: 0.0, max: 100.0, decimals: 0 }),

            31 => Some(SliderSpec { label: "Stay duration", unit: "ms", min: 500.0, max: 5000.0, decimals: 0 }),
            32 => Some(SliderSpec { label: "Fade duration", unit: "ms", min: 100.0, max: 1000.0, decimals: 0 }),
            33 => Some(SliderSpec { label: "Badge font size", unit: "pt", min: 16.0, max: 44.0, decimals: 0 }),
            34 => Some(SliderSpec { label: "Corner roundness", unit: "px", min: 0.0, max: 25.0, decimals: 0 }),
            35 => Some(SliderSpec { label: "Background opacity", unit: "%", min: 10.0, max: 100.0, decimals: 0 }),
            36 => Some(SliderSpec { label: "Screen edge offset", unit: "px", min: 0.0, max: 200.0, decimals: 0 }),
            _ => None,
        }
    }

    fn get_slider_value(id: usize, cfg: &AppConfig) -> f32 {
        match id {
            1 => cfg.highlighter.size,
            2 => cfg.highlighter.edge_softness * 100.0,
            3 => cfg.highlighter.opacity * 100.0,
            10 => cfg.laser.trail_duration_ms as f32,
            11 => cfg.laser.radius,
            20 => cfg.annotation.stroke_width,
            21 => cfg.annotation.min_stroke_width,
            22 => cfg.annotation.max_stroke_width,
            23 => cfg.annotation.toolbar_opacity * 100.0,
            24 => cfg.annotation.stroke_opacity * 100.0,
            25 => cfg.annotation.font_size,
            26 => cfg.annotation.dash_length,
            27 => cfg.annotation.stroke_softness * 100.0,
            31 => cfg.osd.stay_duration_ms as f32,
            32 => cfg.osd.fade_duration_ms as f32,
            33 => cfg.osd.font_size,
            34 => cfg.osd.border_radius,
            35 => cfg.osd.bg_color[3] * 100.0,
            36 => cfg.osd.edge_offset,
            _ => 0.0,
        }
    }

    fn set_slider_value(id: usize, c: &mut AppConfig, raw_val: f32) {
        let Some(spec) = Self::slider_spec(id, c) else {
            return;
        };
        let v = raw_val.clamp(spec.min, spec.max);
        match id {
            1 => c.highlighter.size = v,
            2 => c.highlighter.edge_softness = (v / 100.0).clamp(0.0, 1.0),
            3 => c.highlighter.opacity = (v / 100.0).clamp(0.1, 1.0),
            10 => c.laser.trail_duration_ms = v.round() as u64,
            11 => c.laser.radius = v,
            20 => {
                c.annotation.stroke_width = v;
                let t = c.annotation.selected_tool.clone();
                c.annotation.save_tool_settings(&t);
            }
            21 => {
                c.annotation.min_stroke_width = v;
                if c.annotation.stroke_width < c.annotation.min_stroke_width {
                    c.annotation.stroke_width = c.annotation.min_stroke_width;
                }
            }
            22 => {
                c.annotation.max_stroke_width = v;
                if c.annotation.stroke_width > c.annotation.max_stroke_width {
                    c.annotation.stroke_width = c.annotation.max_stroke_width;
                }
            }
            23 => c.annotation.toolbar_opacity = (v / 100.0).clamp(0.40, 1.0),
            24 => {
                c.annotation.stroke_opacity = (v / 100.0).clamp(0.05, 1.0);
                let t = c.annotation.selected_tool.clone();
                c.annotation.save_tool_settings(&t);
            }
            25 => c.annotation.font_size = v.round(),
            26 => c.annotation.dash_length = (v * 10.0).round() / 10.0,
            27 => {
                c.annotation.stroke_softness = (v / 100.0).clamp(0.0, 1.0);
                let t = c.annotation.selected_tool.clone();
                c.annotation.save_tool_settings(&t);
            }
            31 => c.osd.stay_duration_ms = v.round() as u64,
            32 => c.osd.fade_duration_ms = v.round() as u64,
            33 => c.osd.font_size = v,
            34 => c.osd.border_radius = v,
            35 => c.osd.bg_color[3] = (v / 100.0).clamp(0.10, 1.0),
            36 => c.osd.edge_offset = v,
            _ => {}
        }
    }

    fn format_slider_number(spec: &SliderSpec, val: f32) -> String {
        if spec.decimals == 0 {
            format!("{:.0}", val)
        } else {
            format!("{:.1}", val)
        }
    }

    fn tab_sliders(tab: SettingsTab) -> Vec<SliderPlacement> {
        match tab {
            SettingsTab::Highlighter => vec![
                SliderPlacement { id: 1, x: IX, y: 164.0, w: CW },
                SliderPlacement { id: 2, x: IX, y: 212.0, w: CW },
                SliderPlacement { id: 3, x: IX, y: 260.0, w: CW },
            ],
            SettingsTab::Laser => vec![
                SliderPlacement { id: 10, x: IX, y: 152.0, w: CW },
                SliderPlacement { id: 11, x: IX, y: 200.0, w: CW },
            ],
            SettingsTab::Annotation => vec![
                SliderPlacement { id: 23, x: IX, y: 160.0, w: COL_W },
                SliderPlacement { id: 24, x: COL2_X, y: 160.0, w: COL_W },
                SliderPlacement { id: 20, x: IX, y: 204.0, w: COL_W },
                SliderPlacement { id: 27, x: COL2_X, y: 204.0, w: COL_W },
                SliderPlacement { id: 21, x: IX, y: 248.0, w: COL_W },
                SliderPlacement { id: 22, x: COL2_X, y: 248.0, w: COL_W },
                SliderPlacement { id: 26, x: IX, y: 292.0, w: COL_W },
                SliderPlacement { id: 25, x: IX, y: 424.0, w: COL_W },
            ],
            SettingsTab::Osd => vec![
                SliderPlacement { id: 31, x: IX, y: 160.0, w: COL_W },
                SliderPlacement { id: 32, x: COL2_X, y: 160.0, w: COL_W },
                SliderPlacement { id: 33, x: IX, y: 208.0, w: COL_W },
                SliderPlacement { id: 34, x: COL2_X, y: 208.0, w: COL_W },
                SliderPlacement { id: 35, x: IX, y: 292.0, w: CW },
                SliderPlacement { id: 36, x: 368.0, y: 432.0, w: 368.0 },
            ],
        }
    }

    fn footer_rects(&self) -> (f32, D2D_RECT_F, D2D_RECT_F) {
        let footer_y = (self.height as f32 - 48.0).max(648.0);
        let btn_h = 32.0;
        let apply_w = 108.0;
        let cancel_w = 92.0;
        let apply_x = self.width as f32 - PAD_X - apply_w;
        let cancel_x = apply_x - 12.0 - cancel_w;
        (
            footer_y,
            make_rect(cancel_x, footer_y, cancel_w, btn_h),
            make_rect(apply_x, footer_y, apply_w, btn_h),
        )
    }

    fn begin_slider_edit(&mut self, sp: SliderPlacement) {
        self.commit_slider_edit();
        let val_str = {
            let Ok(c) = self.config.lock() else { return };
            let Some(spec) = Self::slider_spec(sp.id, &c) else { return };
            Self::format_slider_number(&spec, Self::get_slider_value(sp.id, &c))
        };

        self.editing_slider_id = Some(sp.id);
        let box_x = (sp.x + sp.w - SLIDER_UNIT_W - SLIDER_VAL_BOX_W).round() as i32;
        let box_y = sp.y.round() as i32;

        unsafe {
            let wide: Vec<u16> = val_str.encode_utf16().chain(Some(0)).collect();
            let _ = SetWindowTextW(self.hwnd_edit_slider, PCWSTR(wide.as_ptr()));
            let _ = SetWindowPos(
                self.hwnd_edit_slider,
                HWND::default(),
                box_x,
                box_y,
                SLIDER_VAL_BOX_W as i32,
                22,
                SWP_NOZORDER,
            );
            let _ = ShowWindow(self.hwnd_edit_slider, SW_SHOW);
            let _ = SetFocus(self.hwnd_edit_slider);
            let _ = SendMessageW(self.hwnd_edit_slider, EM_SETSEL_MSG, WPARAM(0), LPARAM(-1));
        }
        self.trigger_repaint();
    }

    pub fn commit_slider_edit(&mut self) {
        let Some(slider_id) = self.editing_slider_id.take() else {
            return;
        };
        let mut updated = false;
        unsafe {
            let len = GetWindowTextLengthW(self.hwnd_edit_slider);
            if len > 0 {
                let mut buf = vec![0u16; (len + 1) as usize];
                let actual = GetWindowTextW(self.hwnd_edit_slider, &mut buf);
                if actual > 0 {
                    let text = String::from_utf16_lossy(&buf[..actual as usize]);
                    if let Ok(mut c) = self.config.lock() {
                        if let Some(spec) = Self::slider_spec(slider_id, &c) {
                            if let Some(clamped) = parse_slider_input(&text, spec.min, spec.max) {
                                Self::set_slider_value(slider_id, &mut c, clamped);
                                updated = true;
                            }
                        }
                    }
                }
            }
            let _ = ShowWindow(self.hwnd_edit_slider, SW_HIDE);
            let _ = SetFocus(self.hwnd);
        }
        if updated {
            self.notify_change();
        } else {
            self.trigger_repaint();
        }
    }

    pub fn cancel_slider_edit(&mut self) {
        if self.editing_slider_id.take().is_some() {
            unsafe {
                let _ = ShowWindow(self.hwnd_edit_slider, SW_HIDE);
                let _ = SetFocus(self.hwnd);
            }
            self.trigger_repaint();
        }
    }

    fn sync_edit_brush(&mut self) {
        let pal = self
            .config
            .lock()
            .map(|c| ui_theme::theme_palette(&c.ui_theme))
            .unwrap_or(&ui_theme::AMBER_NAVY_PALETTE);
        if self.edit_bg_colorref != pal.edit_bg_colorref {
            unsafe {
                if !self.edit_bg_brush.0.is_null() {
                    let _ = DeleteObject(self.edit_bg_brush);
                }
                self.edit_bg_brush = CreateSolidBrush(COLORREF(pal.edit_bg_colorref));
            }
            self.edit_bg_colorref = pal.edit_bg_colorref;
        }
        self.edit_text_colorref = pal.edit_text_colorref;
    }

    pub fn apply_changes(&mut self) {
        self.commit_slider_edit();
        self.sync_edit_brush();
        if let Ok(c) = self.config.lock() {
            let _ = c.save();
            self.saved_config = c.clone();
        }
        self.has_unapplied_changes = false;
        if let Some(ref cb) = self.on_change {
            cb();
        }
        self.trigger_repaint();
    }

    pub fn cancel_changes(&mut self) {
        self.cancel_slider_edit();
        if self.has_unapplied_changes {
            if let Ok(mut c) = self.config.lock() {
                *c = self.saved_config.clone();
            }
            self.sync_edit_brush();
            self.has_unapplied_changes = false;
            if let Some(ref cb) = self.on_change {
                cb();
            }
        }
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn add_emoji_from_input(&mut self) {
        unsafe {
            let len = GetWindowTextLengthW(self.hwnd_edit_emoji);
            if len <= 0 {
                return;
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let actual = GetWindowTextW(self.hwnd_edit_emoji, &mut buf);
            if actual <= 0 {
                return;
            }
            let text = String::from_utf16_lossy(&buf[..actual as usize]);
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return;
            }

            let mut changed = false;
            if let Ok(mut c) = self.config.lock() {
                if c.annotation.custom_emojis.len() < 9 {
                    let emoji_str = trimmed.to_string();
                    if !c.annotation.custom_emojis.iter().any(|e| e == &emoji_str) {
                        c.annotation.custom_emojis.push(emoji_str.clone());
                    }
                    c.annotation.selected_emoji = emoji_str;
                    changed = true;
                }
            }

            if changed {
                let _ = SetWindowTextW(self.hwnd_edit_emoji, w!(""));
                self.notify_change();
            }
        }
    }

    fn hit_test_hover(&self, x: f32, y: f32) -> Option<HoverTarget> {
        let (_, cancel_rect, apply_rect) = self.footer_rects();
        if rect_contains(THEME_BTN_RECT, x, y) {
            return Some(HoverTarget::ThemeToggle);
        }
        if rect_contains(RESET_RECT, x, y) {
            return Some(HoverTarget::Reset);
        }
        if rect_contains(cancel_rect, x, y) {
            return Some(HoverTarget::Cancel);
        }
        if rect_contains(apply_rect, x, y) {
            return Some(HoverTarget::Apply);
        }

        for (i, (tab, _)) in ALL_TABS.iter().enumerate() {
            let r = make_rect(PAD_X + i as f32 * (TAB_W + TAB_GAP), TAB_Y, TAB_W, TAB_H);
            if rect_contains(r, x, y) {
                return Some(HoverTarget::Tab(*tab));
            }
        }

        for sp in Self::tab_sliders(self.active_tab) {
            let val_rect = make_rect(
                sp.x + sp.w - SLIDER_UNIT_W - SLIDER_VAL_BOX_W,
                sp.y,
                SLIDER_VAL_BOX_W,
                22.0,
            );
            if rect_contains(val_rect, x, y) {
                return Some(HoverTarget::SliderValue(sp.id));
            }
            let track_rect = make_rect(sp.x, sp.y + 20.0, sp.w, 18.0);
            if rect_contains(track_rect, x, y) {
                return Some(HoverTarget::SliderTrack(sp.id));
            }
        }

        match self.active_tab {
            SettingsTab::Highlighter => {
                if rect_contains(make_rect(IX + 8.0 * 44.0 + 4.0, 388.0, 112.0, 32.0), x, y) {
                    return Some(HoverTarget::Button(1));
                }
            }
            SettingsTab::Laser => {
                let synced = self.config.lock().map(|c| c.sync_colors).unwrap_or(false);
                if !synced && rect_contains(make_rect(IX + 8.0 * 44.0 + 4.0, 320.0, 112.0, 32.0), x, y) {
                    return Some(HoverTarget::Button(2));
                }
            }
            SettingsTab::Annotation => {
                for f_idx in 0..FONT_FAMILIES.len() {
                    if rect_contains(make_rect(IX + f_idx as f32 * 140.0, 380.0, 132.0, 28.0), x, y) {
                        return Some(HoverTarget::Button(10 + f_idx));
                    }
                }
                if rect_contains(make_rect(ADD_EMOJI_X, EMOJI_ROW_Y + 2.0, ADD_EMOJI_W, 28.0), x, y) {
                    return Some(HoverTarget::Button(20));
                }
                for (idx, &(_, _, bx, bw)) in EMOJI_STYLE_BTNS.iter().enumerate() {
                    if rect_contains(make_rect(bx, EMOJI_STYLE_Y, bw, EMOJI_STYLE_H), x, y) {
                        return Some(HoverTarget::Button(21 + idx));
                    }
                }
            }
            SettingsTab::Osd => {
                if rect_contains(make_rect(IX + 9.0 * 40.0 + 8.0, 360.0, 116.0, 32.0), x, y) {
                    return Some(HoverTarget::Button(30));
                }
                for idx in 0..OSD_POSITIONS.len() {
                    let col = (idx % 3) as f32;
                    let row = (idx / 3) as f32;
                    if rect_contains(make_rect(IX + col * 100.0, 460.0 + row * 40.0, 92.0, 32.0), x, y) {
                        return Some(HoverTarget::Button(40 + idx));
                    }
                }
                for idx in 0..self.cached_monitors.len().min(6) {
                    let col = (idx % 2) as f32;
                    let row = (idx / 2) as f32;
                    if rect_contains(make_rect(368.0 + col * 188.0, 504.0 + row * 40.0, 180.0, 32.0), x, y) {
                        return Some(HoverTarget::Button(60 + idx));
                    }
                }
            }
        }
        None
    }

    fn hit_swatch_index(x: f32, y: f32, start_x: f32, top_y: f32, size: f32, gap: f32, count: usize) -> Option<usize> {
        if !(top_y..=top_y + size).contains(&y) {
            return None;
        }
        (0..count).find(|&idx| {
            let sx = start_x + idx as f32 * (size + gap);
            (sx..=sx + size).contains(&x)
        })
    }

    // =========================================================================
    // Rendering (TR/BL Snipped Rectangle Futuristic HUD Theme)
    // =========================================================================

    pub fn render(&mut self) -> Result<()> {
        if self.render_target.is_none() {
            self.create_render_target()?;
        }
        let Some(hwnd_rt) = self.render_target.clone() else {
            return Ok(());
        };
        let rt: ID2D1RenderTarget = hwnd_rt.cast()?;
        let cfg = self.config.lock().map(|c| c.clone()).unwrap_or_default();
        let pal = ui_theme::theme_palette(&cfg.ui_theme);

        unsafe {
            rt.BeginDraw();
            rt.Clear(Some(&pal.bg_canvas));

            // 1. Header
            let title_brush = self.brushes.get(&rt, pal.text_primary)?;
            let title_wide: Vec<u16> = "ScreenTools".encode_utf16().collect();
            rt.DrawText(
                &title_wide,
                &self.text_format_title,
                &make_rect(PAD_X, 12.0, 300.0, 24.0),
                &title_brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            let sub_brush = self.brushes.get(&rt, pal.text_muted)?;
            let sub_wide: Vec<u16> = "Annotation, pointer, and overlay controls".encode_utf16().collect();
            rt.DrawText(
                &sub_wide,
                &self.text_format_small,
                &make_rect(PAD_X, 36.0, 360.0, 18.0),
                &sub_brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            // Theme toggle icon button (just before Reset defaults: Amber Navy <-> Monochrome)
            let theme_hov = self.hover_target == Some(HoverTarget::ThemeToggle);
            ui_theme::draw_snipped_box(
                &rt,
                &self.d2d_factory,
                &mut self.brushes,
                THEME_BTN_RECT,
                BTN_CUT,
                Some(if theme_hov { pal.bg_control_hover } else { pal.bg_control }),
                Some((if theme_hov { pal.border_hover } else { pal.border_control }, 1.0)),
            )?;
            ui_theme::draw_theme_toggle_icon(
                &rt,
                &self.d2d_factory,
                &mut self.brushes,
                (THEME_BTN_RECT.left + THEME_BTN_RECT.right) * 0.5,
                (THEME_BTN_RECT.top + THEME_BTN_RECT.bottom) * 0.5,
                7.5,
                pal,
            )?;

            // Reset defaults button (TR/BL snipped)
            let reset_hov = self.hover_target == Some(HoverTarget::Reset);
            ui_theme::draw_snipped_box(
                &rt,
                &self.d2d_factory,
                &mut self.brushes,
                RESET_RECT,
                BTN_CUT,
                Some(if reset_hov { pal.bg_control_hover } else { pal.bg_control }),
                Some((if reset_hov { pal.border_hover } else { pal.border_control }, 1.0)),
            )?;
            let reset_brush = self.brushes.get(&rt, pal.text_primary)?;
            let reset_wide: Vec<u16> = "Reset defaults".encode_utf16().collect();
            rt.DrawText(
                &reset_wide,
                &self.text_format_center,
                &RESET_RECT,
                &reset_brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            // 2. Navigation Tabs (TR/BL snipped)
            for (i, (tab_type, tab_name)) in ALL_TABS.iter().enumerate() {
                let r = make_rect(PAD_X + i as f32 * (TAB_W + TAB_GAP), TAB_Y, TAB_W, TAB_H);
                let is_active = self.active_tab == *tab_type;
                let is_hov = self.hover_target == Some(HoverTarget::Tab(*tab_type));
                let (bg, brd, txt) = if is_active {
                    (pal.bg_active_tint, pal.accent_border, pal.text_primary)
                } else if is_hov {
                    (pal.bg_control_hover, pal.border_hover, pal.text_primary)
                } else {
                    (pal.bg_surface, pal.border_subtle, pal.text_secondary)
                };
                ui_theme::draw_snipped_box(
                    &rt,
                    &self.d2d_factory,
                    &mut self.brushes,
                    r,
                    TAB_CUT,
                    Some(bg),
                    Some((brd, 1.0)),
                )?;
                if is_active {
                    ui_theme::draw_chamfer_ticks(&rt, &mut self.brushes, r, TAB_CUT, pal.accent, 1.4)?;
                }
                let t_brush = self.brushes.get(&rt, txt)?;
                let wide_tab: Vec<u16> = tab_name.encode_utf16().collect();
                rt.DrawText(
                    &wide_tab,
                    &self.text_format_center,
                    &r,
                    &t_brush,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }

            // 3. Active Tab Content
            match self.active_tab {
                SettingsTab::Highlighter => self.render_highlighter_tab(&rt, &cfg, pal)?,
                SettingsTab::Laser => self.render_laser_tab(&rt, &cfg, pal)?,
                SettingsTab::Annotation => self.render_annotation_tab(&rt, &cfg, pal)?,
                SettingsTab::Osd => self.render_osd_tab(&rt, &cfg, pal)?,
            }

            // 4. Footer Bar: Status + Cancel + Apply
            let (footer_y, cancel_rect, apply_rect) = self.footer_rects();
            let div_brush = self.brushes.get(&rt, pal.border_subtle)?;
            rt.DrawLine(
                D2D_POINT_2F { x: PAD_X, y: footer_y - 12.0 },
                D2D_POINT_2F { x: self.width as f32 - PAD_X, y: footer_y - 12.0 },
                &div_brush,
                1.0,
                None,
            );

            // Geometric status indicator (no unicode dots/checkmarks)
            let status_rect = make_rect(PAD_X + 18.0, footer_y + 8.0, 460.0, 20.0);
            if self.has_unapplied_changes {
                ui_theme::draw_snipped_box(
                    &rt,
                    &self.d2d_factory,
                    &mut self.brushes,
                    make_rect(PAD_X, footer_y + 12.0, 8.0, 8.0),
                    2.0,
                    Some(pal.semantic_pending),
                    None,
                )?;
                let b = self.brushes.get(&rt, pal.semantic_pending)?;
                let msg: Vec<u16> = "Unsaved changes — click Apply to save".encode_utf16().collect();
                rt.DrawText(&msg, &self.text_format_small, &status_rect, &b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);
            } else {
                ui_theme::draw_check_mark(
                    &rt,
                    &mut self.brushes,
                    PAD_X + 5.0,
                    footer_y + 16.0,
                    pal.semantic_positive,
                    self.round_stroke.as_ref(),
                )?;
                let b = self.brushes.get(&rt, pal.text_muted)?;
                let msg: Vec<u16> = "All settings applied".encode_utf16().collect();
                rt.DrawText(&msg, &self.text_format_small, &status_rect, &b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);
            }

            let cancel_hov = self.hover_target == Some(HoverTarget::Cancel);
            ui_theme::draw_snipped_box(
                &rt,
                &self.d2d_factory,
                &mut self.brushes,
                cancel_rect,
                BTN_CUT,
                Some(if cancel_hov { pal.bg_control_hover } else { pal.bg_control }),
                Some((if cancel_hov { pal.border_hover } else { pal.border_control }, 1.0)),
            )?;
            let c_brush = self.brushes.get(&rt, pal.text_primary)?;
            let cancel_lbl: Vec<u16> = "Cancel".encode_utf16().collect();
            rt.DrawText(&cancel_lbl, &self.text_format_center, &cancel_rect, &c_brush, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);

            let apply_hov = self.hover_target == Some(HoverTarget::Apply);
            let (a_bg, a_brd, a_txt) = if self.has_unapplied_changes {
                (
                    if apply_hov { pal.accent_text } else { pal.accent },
                    pal.accent,
                    pal.text_on_accent,
                )
            } else {
                (pal.bg_disabled, pal.border_subtle, pal.text_muted)
            };
            ui_theme::draw_snipped_box(
                &rt,
                &self.d2d_factory,
                &mut self.brushes,
                apply_rect,
                BTN_CUT,
                Some(a_bg),
                Some((a_brd, 1.0)),
            )?;
            let a_brush = self.brushes.get(&rt, a_txt)?;
            let apply_lbl: Vec<u16> = (if self.has_unapplied_changes { "Apply" } else { "Applied" }).encode_utf16().collect();
            rt.DrawText(&apply_lbl, &self.text_format_center, &apply_rect, &a_brush, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);

            rt.EndDraw(None, None)?;
        }
        Ok(())
    }

    unsafe fn render_card(&mut self, rt: &ID2D1RenderTarget, pal: &ui_theme::ThemePalette, rect: D2D_RECT_F) -> Result<()> {
        ui_theme::draw_snipped_box(
            rt,
            &self.d2d_factory,
            &mut self.brushes,
            rect,
            CARD_CUT,
            Some(pal.bg_surface),
            Some((pal.border_subtle, 1.0)),
        )?;
        ui_theme::draw_chamfer_ticks(rt, &mut self.brushes, rect, CARD_CUT, pal.accent_dim, 1.2)
    }

    unsafe fn render_section_title(
        &mut self,
        rt: &ID2D1RenderTarget,
        pal: &ui_theme::ThemePalette,
        title: &str,
        x: f32,
        y: f32,
        w: f32,
    ) -> Result<()> {
        let brush = self.brushes.get(rt, pal.text_primary)?;
        let wide: Vec<u16> = title.encode_utf16().collect();
        rt.DrawText(
            &wide,
            &self.text_format_heading,
            &make_rect(x, y, w, 20.0),
            &brush,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        Ok(())
    }

    unsafe fn render_slider_by_placement(
        &mut self,
        rt: &ID2D1RenderTarget,
        pal: &ui_theme::ThemePalette,
        cfg: &AppConfig,
        sp: SliderPlacement,
    ) -> Result<()> {
        let Some(spec) = Self::slider_spec(sp.id, cfg) else {
            return Ok(());
        };
        let val = Self::get_slider_value(sp.id, cfg);
        let frac = ((val - spec.min) / (spec.max - spec.min).max(1e-4)).clamp(0.0, 1.0);
        let val_str = Self::format_slider_number(&spec, val);

        let box_x = sp.x + sp.w - SLIDER_UNIT_W - SLIDER_VAL_BOX_W;
        let label_brush = self.brushes.get(rt, pal.text_secondary)?;
        let wide_label: Vec<u16> = spec.label.encode_utf16().collect();
        rt.DrawText(
            &wide_label,
            &self.text_format_body,
            &make_rect(sp.x, sp.y + 1.0, box_x - sp.x - 8.0, 20.0),
            &label_brush,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );

        // Editable numeric value box (TR/BL snipped)
        let is_editing = self.editing_slider_id == Some(sp.id);
        let is_val_hov = self.hover_target == Some(HoverTarget::SliderValue(sp.id));
        let val_rect = make_rect(box_x, sp.y, SLIDER_VAL_BOX_W, 22.0);
        let box_brd = if is_editing {
            pal.accent
        } else if is_val_hov {
            pal.border_hover
        } else {
            pal.border_control
        };
        ui_theme::draw_snipped_box(
            rt,
            &self.d2d_factory,
            &mut self.brushes,
            val_rect,
            INPUT_CUT,
            Some(pal.bg_input),
            Some((box_brd, if is_editing { 1.4 } else { 1.0 })),
        )?;

        if !is_editing {
            let val_brush = self.brushes.get(rt, pal.accent_text)?;
            let wide_val: Vec<u16> = val_str.encode_utf16().collect();
            rt.DrawText(
                &wide_val,
                &self.text_format_value,
                &D2D_RECT_F {
                    left: val_rect.left + 4.0,
                    top: val_rect.top,
                    right: val_rect.right - 6.0,
                    bottom: val_rect.bottom,
                },
                &val_brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }

        let unit_brush = self.brushes.get(rt, pal.text_muted)?;
        let wide_unit: Vec<u16> = spec.unit.encode_utf16().collect();
        rt.DrawText(
            &wide_unit,
            &self.text_format_small,
            &make_rect(sp.x + sp.w - SLIDER_UNIT_W + 4.0, sp.y + 3.0, SLIDER_UNIT_W - 4.0, 18.0),
            &unit_brush,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );

        // Futuristic snipped horizontal slider bar (no circular thumb dot)
        let is_track_hov = self.hover_target == Some(HoverTarget::SliderTrack(sp.id))
            || self.is_dragging_slider == Some(sp.id);
        ui_theme::draw_snipped_slider(
            rt,
            &self.d2d_factory,
            &mut self.brushes,
            make_rect(sp.x, sp.y + 26.0, sp.w, SLIDER_TRACK_H),
            frac,
            pal.bg_track,
            Some(if is_track_hov { pal.border_hover } else { pal.border_subtle }),
            if is_track_hov { pal.accent_text } else { pal.accent },
        )
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn render_toggle(
        &mut self,
        rt: &ID2D1RenderTarget,
        pal: &ui_theme::ThemePalette,
        label: &str,
        enabled: bool,
        x: f32,
        y: f32,
        w: f32,
    ) -> Result<()> {
        let label_brush = self.brushes.get(rt, pal.text_secondary)?;
        let wide_label: Vec<u16> = label.encode_utf16().collect();
        rt.DrawText(
            &wide_label,
            &self.text_format_body,
            &make_rect(x, y + 2.0, w - 56.0, 22.0),
            &label_brush,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );

        // Hardware-style snipped toggle switch
        let sw_rect = make_rect(x + w - 44.0, y + 1.0, 44.0, 22.0);
        ui_theme::draw_snipped_box(
            rt,
            &self.d2d_factory,
            &mut self.brushes,
            sw_rect,
            5.0,
            Some(if enabled { pal.bg_active_tint } else { pal.bg_input }),
            Some((if enabled { pal.accent_border } else { pal.border_control }, 1.0)),
        )?;
        let thumb_x = if enabled { sw_rect.right - 22.0 } else { sw_rect.left + 4.0 };
        let thumb_rect = make_rect(thumb_x, sw_rect.top + 4.0, 18.0, 14.0);
        ui_theme::draw_snipped_box(
            rt,
            &self.d2d_factory,
            &mut self.brushes,
            thumb_rect,
            3.5,
            Some(if enabled { pal.accent } else { pal.text_muted }),
            None,
        )
    }

    unsafe fn render_pill(
        &mut self,
        rt: &ID2D1RenderTarget,
        pal: &ui_theme::ThemePalette,
        rect: D2D_RECT_F,
        label: &str,
        selected: bool,
        hovered: bool,
    ) -> Result<()> {
        let (bg, brd, txt) = if selected {
            (
                if hovered { pal.bg_active_hover } else { pal.bg_active_tint },
                pal.accent_border,
                pal.text_primary,
            )
        } else {
            (
                if hovered { pal.bg_control_hover } else { pal.bg_control },
                if hovered { pal.border_hover } else { pal.border_subtle },
                if hovered { pal.text_primary } else { pal.text_secondary },
            )
        };
        ui_theme::draw_snipped_box(
            rt,
            &self.d2d_factory,
            &mut self.brushes,
            rect,
            PILL_CUT,
            Some(bg),
            Some((brd, 1.0)),
        )?;
        if selected {
            ui_theme::draw_chamfer_ticks(rt, &mut self.brushes, rect, PILL_CUT, pal.accent, 1.2)?;
        }
        let b = self.brushes.get(rt, txt)?;
        let wide: Vec<u16> = label.encode_utf16().collect();
        rt.DrawText(
            &wide,
            &self.text_format_center,
            &rect,
            &b,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn render_color_swatches(
        &mut self,
        rt: &ID2D1RenderTarget,
        pal: &ui_theme::ThemePalette,
        presets: &[[f32; 3]],
        active_rgb: [f32; 3],
        locked: bool,
        start_x: f32,
        y: f32,
        size: f32,
        gap: f32,
    ) -> Result<()> {
        let alpha = if locked { 0.25 } else { 1.0 };
        for (idx, c) in presets.iter().enumerate() {
            let rect = make_rect(start_x + idx as f32 * (size + gap), y, size, size);
            let is_sel = !locked
                && (c[0] - active_rgb[0]).abs() < 0.035
                && (c[1] - active_rgb[1]).abs() < 0.035
                && (c[2] - active_rgb[2]).abs() < 0.035;
            let border = if locked {
                (pal.border_subtle, 1.0)
            } else if is_sel {
                (pal.text_primary, 1.8)
            } else {
                (ui_theme::rgba(0.0, 0.0, 0.0, 0.35), 1.0)
            };
            ui_theme::draw_snipped_box(
                rt,
                &self.d2d_factory,
                &mut self.brushes,
                rect,
                SWATCH_CUT,
                Some(ui_theme::rgba(c[0], c[1], c[2], alpha)),
                Some(border),
            )?;
        }
        Ok(())
    }

    unsafe fn render_highlighter_tab(&mut self, rt: &ID2D1RenderTarget, cfg: &AppConfig, pal: &ui_theme::ThemePalette) -> Result<()> {
        self.render_card(rt, pal, make_rect(CARD_X, 112.0, CARD_W, 208.0))?;
        self.render_toggle(rt, pal, "Enable mouse cursor highlighter", cfg.highlighter.enabled, IX, 128.0, CW)?;
        for sp in Self::tab_sliders(SettingsTab::Highlighter) {
            self.render_slider_by_placement(rt, pal, cfg, sp)?;
        }

        self.render_card(rt, pal, make_rect(CARD_X, 332.0, CARD_W, 152.0))?;
        let title = format!(
            "Highlighter color — {} ({})",
            get_color_name(cfg.highlighter.color),
            get_hex_string(cfg.highlighter.color)
        );
        self.render_section_title(rt, pal, &title, IX, 348.0, CW)?;

        let hint_b = self.brushes.get(rt, pal.text_muted)?;
        let hint: Vec<u16> = "Left-click to select  •  Right-click a swatch to customize".encode_utf16().collect();
        rt.DrawText(&hint, &self.text_format_small, &make_rect(IX, 368.0, CW, 16.0), &hint_b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);

        self.render_color_swatches(rt, pal, &cfg.annotation.color_presets, cfg.highlighter.color, false, IX, 388.0, 32.0, 12.0)?;
        self.render_pill(
            rt,
            pal,
            make_rect(IX + 8.0 * 44.0 + 4.0, 388.0, 112.0, 32.0),
            "Custom color",
            false,
            self.hover_target == Some(HoverTarget::Button(1)),
        )?;
        self.render_toggle(rt, pal, "Sync color across highlighter, laser, and drawing", cfg.sync_colors, IX, 440.0, CW)
    }

    unsafe fn render_laser_tab(&mut self, rt: &ID2D1RenderTarget, cfg: &AppConfig, pal: &ui_theme::ThemePalette) -> Result<()> {
        self.render_card(rt, pal, make_rect(CARD_X, 112.0, CARD_W, 144.0))?;
        self.render_section_title(rt, pal, "Beam and trail timing", IX, 128.0, CW)?;
        for sp in Self::tab_sliders(SettingsTab::Laser) {
            self.render_slider_by_placement(rt, pal, cfg, sp)?;
        }

        self.render_card(rt, pal, make_rect(CARD_X, 268.0, CARD_W, 136.0))?;
        let name = get_color_name(cfg.laser.color);
        let hex = get_hex_string(cfg.laser.color);
        let (title, hint_str) = if cfg.sync_colors {
            (
                format!("Laser color — {} ({}) [synced]", name, hex),
                "Synced with Highlighter. Disable sync in Highlighter tab to customize separately",
            )
        } else {
            (
                format!("Laser color — {} ({})", name, hex),
                "Left-click to select  •  Right-click a swatch to customize",
            )
        };
        self.render_section_title(rt, pal, &title, IX, 284.0, CW)?;
        let hint_b = self.brushes.get(rt, pal.text_muted)?;
        let hint_w: Vec<u16> = hint_str.encode_utf16().collect();
        rt.DrawText(&hint_w, &self.text_format_small, &make_rect(IX, 304.0, CW, 16.0), &hint_b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);

        self.render_color_swatches(rt, pal, &cfg.annotation.color_presets, cfg.laser.color, cfg.sync_colors, IX, 320.0, 32.0, 12.0)?;
        if !cfg.sync_colors {
            self.render_pill(
                rt,
                pal,
                make_rect(IX + 8.0 * 44.0 + 4.0, 320.0, 112.0, 32.0),
                "Custom color",
                false,
                self.hover_target == Some(HoverTarget::Button(2)),
            )?;
        }

        let tip_b = self.brushes.get(rt, pal.text_secondary)?;
        let tip: Vec<u16> = "Left-click the tray icon to cycle Highlighter, Laser, and Drawing mode".encode_utf16().collect();
        rt.DrawText(&tip, &self.text_format_small, &make_rect(IX, 368.0, CW, 18.0), &tip_b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);
        Ok(())
    }

    unsafe fn render_annotation_tab(&mut self, rt: &ID2D1RenderTarget, cfg: &AppConfig, pal: &ui_theme::ThemePalette) -> Result<()> {
        // Card 1: Panel & brush controls
        self.render_card(rt, pal, make_rect(CARD_X, 112.0, CARD_W, 228.0))?;
        self.render_toggle(rt, pal, "Show floating panel", cfg.annotation.show_toolbar, IX, 124.0, COL_W)?;
        self.render_toggle(rt, pal, "Sync size, opacity, softness", cfg.annotation.sync_tool_settings, COL2_X, 124.0, COL_W)?;

        for sp in Self::tab_sliders(SettingsTab::Annotation) {
            if sp.id != 25 {
                self.render_slider_by_placement(rt, pal, cfg, sp)?;
            }
        }
        let note_b = self.brushes.get(rt, pal.text_muted)?;
        let dash_note: Vec<u16> = "0.0 px draws round dots  •  above 0.2 px draws dashes".encode_utf16().collect();
        rt.DrawText(&dash_note, &self.text_format_small, &make_rect(COL2_X, 304.0, COL_W, 18.0), &note_b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);

        // Card 2: Text & drawing color
        self.render_card(rt, pal, make_rect(CARD_X, 352.0, CARD_W, 140.0))?;
        self.render_section_title(rt, pal, "Text tool and drawing color", IX, 360.0, CW)?;
        for (f_idx, &fam) in FONT_FAMILIES.iter().enumerate() {
            self.render_pill(
                rt,
                pal,
                make_rect(IX + f_idx as f32 * 140.0, 380.0, 132.0, 28.0),
                fam,
                cfg.annotation.font_family == fam,
                self.hover_target == Some(HoverTarget::Button(10 + f_idx)),
            )?;
        }
        self.render_slider_by_placement(rt, pal, cfg, SliderPlacement { id: 25, x: IX, y: 424.0, w: COL_W })?;

        let label_b = self.brushes.get(rt, pal.text_secondary)?;
        let c_label = if cfg.sync_colors {
            format!("Color: {} ({}) [synced]", get_color_name(cfg.annotation.current_color), get_hex_string(cfg.annotation.current_color))
        } else {
            format!("Color: {} ({})", get_color_name(cfg.annotation.current_color), get_hex_string(cfg.annotation.current_color))
        };
        let c_wide: Vec<u16> = c_label.encode_utf16().collect();
        rt.DrawText(&c_wide, &self.text_format_body, &make_rect(COL2_X, 420.0, COL_W, 20.0), &label_b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);
        self.render_color_swatches(rt, pal, &cfg.annotation.color_presets, cfg.annotation.current_color, cfg.sync_colors, COL2_X, 444.0, 26.0, 7.0)?;
        if !cfg.sync_colors {
            self.render_pill(
                rt,
                pal,
                make_rect(COL2_X + 264.0, 444.0, 72.0, 26.0),
                "Custom",
                false,
                false,
            )?;
        }

        // Card 3: Emoji stamps
        self.render_card(rt, pal, make_rect(CARD_X, 504.0, CARD_W, 132.0))?;
        self.render_section_title(rt, pal, "Emoji stamps", IX, 516.0, 140.0)?;
        let emoji_hint: Vec<u16> = "Click to select  •  Right-click to remove  •  Win+. for picker".encode_utf16().collect();
        rt.DrawText(
            &emoji_hint,
            &self.text_format_small,
            &make_rect(IX + 112.0, 518.0, CW - 112.0, 18.0),
            &note_b,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );

        let style_mode = EmojiStyleMode::from_config(&cfg.annotation.emoji_style, cfg.annotation.emoji_filled);
        let raw_rgb = if cfg.annotation.invert_color {
            [pal.text_primary.r, pal.text_primary.g, pal.text_primary.b]
        } else {
            cfg.annotation.current_color
        };
        let ink_lum = 0.299 * raw_rgb[0] + 0.587 * raw_rgb[1] + 0.114 * raw_rgb[2];
        let needs_light_plate = style_mode != EmojiStyleMode::Color && ink_lum < 0.18;
        let tint_col = ui_theme::rgba(raw_rgb[0], raw_rgb[1], raw_rgb[2], 1.0);

        for (idx, emoji_char) in cfg.annotation.custom_emojis.iter().enumerate().take(9) {
            let e_rect = make_rect(
                IX + idx as f32 * (EMOJI_SLOT_SIZE + EMOJI_SLOT_GAP),
                EMOJI_ROW_Y,
                EMOJI_SLOT_SIZE,
                EMOJI_SLOT_SIZE,
            );
            let is_sel = cfg.annotation.selected_emoji == *emoji_char;
            let tile_bg = if needs_light_plate {
                ui_theme::rgba(0.76, 0.80, 0.85, 1.0)
            } else if is_sel {
                pal.bg_active_tint
            } else {
                pal.bg_control
            };
            ui_theme::draw_snipped_box(
                rt,
                &self.d2d_factory,
                &mut self.brushes,
                e_rect,
                SWATCH_CUT,
                Some(tile_bg),
                Some((if is_sel { pal.accent_border } else { pal.border_subtle }, if is_sel { 1.6 } else { 1.0 })),
            )?;
            let wide_e: Vec<u16> = emoji_char.encode_utf16().collect();
            self.draw_styled_emoji(
                rt,
                pal,
                &wide_e,
                &self.text_format_emoji.clone(),
                e_rect,
                style_mode,
                tint_col,
                tile_bg,
                1.1,
            )?;
        }

        let can_add = cfg.annotation.custom_emojis.len() < 9;
        let add_hov = self.hover_target == Some(HoverTarget::Button(20));
        let add_rect = make_rect(ADD_EMOJI_X, EMOJI_ROW_Y + 2.0, ADD_EMOJI_W, 28.0);
        ui_theme::draw_snipped_box(
            rt,
            &self.d2d_factory,
            &mut self.brushes,
            add_rect,
            PILL_CUT,
            Some(if can_add {
                if add_hov { pal.accent_text } else { pal.accent }
            } else {
                pal.bg_disabled
            }),
            Some((if can_add { pal.accent } else { pal.border_subtle }, 1.0)),
        )?;
        let add_b = self.brushes.get(rt, if can_add { pal.text_on_accent } else { pal.text_muted })?;
        let add_lbl: Vec<u16> = "Add emoji".encode_utf16().collect();
        rt.DrawText(
            &add_lbl,
            &self.text_format_center,
            &add_rect,
            &add_b,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );

        let count_str = format!("{}/9 slots", cfg.annotation.custom_emojis.len());
        let count_w: Vec<u16> = count_str.encode_utf16().collect();
        rt.DrawText(
            &count_w,
            &self.text_format_small,
            &make_rect(ADD_EMOJI_X + ADD_EMOJI_W + 12.0, EMOJI_ROW_Y + 8.0, 104.0, 20.0),
            &note_b,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );

        // Row 2: 3 style buttons (Color, Flat, Outlined) + concise mode note
        let style_w: Vec<u16> = "Stamp style".encode_utf16().collect();
        rt.DrawText(
            &style_w,
            &self.text_format_body,
            &make_rect(IX, EMOJI_STYLE_Y + 6.0, 76.0, 20.0),
            &label_b,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        for (idx, &(mode, label, bx, bw)) in EMOJI_STYLE_BTNS.iter().enumerate() {
            self.render_pill(
                rt,
                pal,
                make_rect(bx, EMOJI_STYLE_Y, bw, EMOJI_STYLE_H),
                label,
                style_mode == mode,
                self.hover_target == Some(HoverTarget::Button(21 + idx)),
            )?;
        }
        let desc_w: Vec<u16> = style_mode.description(cfg.annotation.invert_color).encode_utf16().collect();
        rt.DrawText(
            &desc_w,
            &self.text_format_small,
            &make_rect(416.0, EMOJI_STYLE_Y + 7.0, 320.0, 18.0),
            &note_b,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_styled_emoji(
        &mut self,
        rt: &ID2D1RenderTarget,
        pal: &ui_theme::ThemePalette,
        wide_text: &[u16],
        text_format: &IDWriteTextFormat,
        rect: D2D_RECT_F,
        mode: EmojiStyleMode,
        tint_col: D2D1_COLOR_F,
        bg_col: D2D1_COLOR_F,
        outline_px: f32,
    ) -> Result<()> {
        match mode {
            EmojiStyleMode::Color => {
                let brush = self.brushes.get(rt, pal.text_primary)?;
                rt.DrawText(
                    wide_text,
                    text_format,
                    &rect,
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            EmojiStyleMode::Flat => {
                let brush = self.brushes.get(rt, tint_col)?;
                rt.DrawText(
                    wide_text,
                    text_format,
                    &rect,
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            EmojiStyleMode::Outlined => {
                let brush = self.brushes.get(rt, tint_col)?;
                let d = outline_px;
                let diag = d * std::f32::consts::FRAC_1_SQRT_2;
                let offsets = [
                    (-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d),
                    (-diag, -diag), (diag, diag), (-diag, diag), (diag, -diag),
                ];
                for (dx, dy) in offsets {
                    let off_rect = D2D_RECT_F {
                        left: rect.left + dx,
                        top: rect.top + dy,
                        right: rect.right + dx,
                        bottom: rect.bottom + dy,
                    };
                    rt.DrawText(
                        wide_text,
                        text_format,
                        &off_rect,
                        &brush,
                        D2D1_DRAW_TEXT_OPTIONS_NONE,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                let carve = self.brushes.get(rt, bg_col)?;
                rt.DrawText(
                    wide_text,
                    text_format,
                    &rect,
                    &carve,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }
        Ok(())
    }

    unsafe fn render_osd_tab(&mut self, rt: &ID2D1RenderTarget, cfg: &AppConfig, pal: &ui_theme::ThemePalette) -> Result<()> {
        // Card 1: Visibility, timing & typography
        self.render_card(rt, pal, make_rect(CARD_X, 112.0, CARD_W, 152.0))?;
        self.render_toggle(rt, pal, "Enable keystroke OSD overlay", cfg.osd.enabled, IX, 124.0, CW)?;
        for sp in Self::tab_sliders(SettingsTab::Osd) {
            if sp.id != 35 && sp.id != 36 {
                self.render_slider_by_placement(rt, pal, cfg, sp)?;
            }
        }

        // Card 2: Background color & opacity
        self.render_card(rt, pal, make_rect(CARD_X, 276.0, CARD_W, 132.0))?;
        self.render_slider_by_placement(rt, pal, cfg, SliderPlacement { id: 35, x: IX, y: 292.0, w: CW })?;
        let bg_rgb = [cfg.osd.bg_color[0], cfg.osd.bg_color[1], cfg.osd.bg_color[2]];
        let bg_title = format!("Background color — {} ({})", get_color_name(bg_rgb), get_hex_string(bg_rgb));
        self.render_section_title(rt, pal, &bg_title, IX, 336.0, CW)?;

        let mut all_swatches = Vec::with_capacity(1 + cfg.annotation.color_presets.len());
        all_swatches.push(OSD_DEFAULT_BG_RGB);
        all_swatches.extend_from_slice(&cfg.annotation.color_presets);
        self.render_color_swatches(rt, pal, &all_swatches, bg_rgb, false, IX, 360.0, 32.0, 8.0)?;
        self.render_pill(
            rt,
            pal,
            make_rect(IX + all_swatches.len() as f32 * 40.0 + 8.0, 360.0, 116.0, 32.0),
            "Custom color",
            false,
            self.hover_target == Some(HoverTarget::Button(30)),
        )?;

        // Card 3: Position, edge offset & target monitor
        self.render_card(rt, pal, make_rect(CARD_X, 420.0, CARD_W, 212.0))?;
        self.render_section_title(rt, pal, "Screen position", IX, 432.0, 292.0)?;
        for (idx, (key, label)) in OSD_POSITIONS.iter().enumerate() {
            let col = (idx % 3) as f32;
            let row = (idx / 3) as f32;
            self.render_pill(
                rt,
                pal,
                make_rect(IX + col * 100.0, 460.0 + row * 40.0, 92.0, 32.0),
                label,
                cfg.osd.position == *key,
                self.hover_target == Some(HoverTarget::Button(40 + idx)),
            )?;
        }

        self.render_slider_by_placement(rt, pal, cfg, SliderPlacement { id: 36, x: 368.0, y: 432.0, w: 368.0 })?;
        self.render_section_title(rt, pal, "Target monitor", 368.0, 476.0, 368.0)?;
        let monitors = self.cached_monitors.clone();
        for (idx, (key, label)) in monitors.iter().enumerate().take(6) {
            let col = (idx % 2) as f32;
            let row = (idx / 2) as f32;
            self.render_pill(
                rt,
                pal,
                make_rect(368.0 + col * 188.0, 504.0 + row * 40.0, 180.0, 32.0),
                label,
                cfg.osd.monitor == *key,
                self.hover_target == Some(HoverTarget::Button(60 + idx)),
            )?;
        }
        Ok(())
    }

    // =========================================================================
    // Input Handling (deferred disk save: writes only on Apply)
    // =========================================================================

    pub fn handle_mouse_down(&mut self, x: f32, y: f32) {
        self.commit_slider_edit();

        let (_, cancel_rect, apply_rect) = self.footer_rects();
        if rect_contains(apply_rect, x, y) {
            self.apply_changes();
            return;
        }
        if rect_contains(cancel_rect, x, y) {
            self.cancel_changes();
            return;
        }

        if rect_contains(THEME_BTN_RECT, x, y) {
            if let Ok(mut c) = self.config.lock() {
                let next = ui_theme::UiThemeKind::from_config(&c.ui_theme).toggled();
                c.ui_theme = next.as_str().to_string();
            }
            self.sync_edit_brush();
            self.notify_change();
            return;
        }

        if rect_contains(RESET_RECT, x, y) {
            self.cancel_slider_edit();
            if let Ok(mut c) = self.config.lock() {
                *c = AppConfig::default();
            }
            self.sync_edit_brush();
            self.notify_change();
            return;
        }

        for (i, (tab, _)) in ALL_TABS.iter().enumerate() {
            let r = make_rect(PAD_X + i as f32 * (TAB_W + TAB_GAP), TAB_Y, TAB_W, TAB_H);
            if rect_contains(r, x, y) {
                self.active_tab = *tab;
                if *tab == SettingsTab::Osd {
                    self.cached_monitors = Self::build_monitor_options();
                }
                self.hover_target = None;
                self.update_tab_visibility();
                self.trigger_repaint();
                return;
            }
        }

        for sp in Self::tab_sliders(self.active_tab) {
            let val_rect = make_rect(
                sp.x + sp.w - SLIDER_UNIT_W - SLIDER_VAL_BOX_W,
                sp.y,
                SLIDER_VAL_BOX_W,
                22.0,
            );
            if rect_contains(val_rect, x, y) {
                self.begin_slider_edit(sp);
                return;
            }
            if rect_contains(make_rect(sp.x, sp.y + 20.0, sp.w, 18.0), x, y) {
                self.is_dragging_slider = Some(sp.id);
                self.update_slider_from_mouse(sp.id, x, sp.x, sp.w);
                return;
            }
        }

        match self.active_tab {
            SettingsTab::Highlighter => self.handle_highlighter_click(x, y),
            SettingsTab::Laser => self.handle_laser_click(x, y),
            SettingsTab::Annotation => self.handle_annotation_click(x, y),
            SettingsTab::Osd => self.handle_osd_click(x, y),
        }
    }

    fn handle_highlighter_click(&mut self, x: f32, y: f32) {
        if rect_contains(make_rect(IX, 124.0, CW, 28.0), x, y) {
            if let Ok(mut c) = self.config.lock() {
                c.highlighter.enabled = !c.highlighter.enabled;
                if c.highlighter.enabled {
                    c.laser.enabled = false;
                }
            }
            self.notify_change();
            return;
        }
        let preset_count = self.config.lock().map(|c| c.annotation.color_presets.len()).unwrap_or(0);
        if let Some(idx) = Self::hit_swatch_index(x, y, IX, 388.0, 32.0, 12.0, preset_count) {
            if let Ok(mut c) = self.config.lock() {
                let col = c.annotation.color_presets[idx];
                c.highlighter.color = col;
                if c.sync_colors {
                    c.laser.color = col;
                    c.annotation.current_color = col;
                }
            }
            self.notify_change();
            return;
        }
        if rect_contains(make_rect(IX + 8.0 * 44.0 + 4.0, 388.0, 112.0, 32.0), x, y) {
            let init = self.config.lock().map(|c| c.highlighter.color).unwrap_or([1.0, 1.0, 1.0]);
            if let Some(col) = open_system_color_picker(self.hwnd, init) {
                if let Ok(mut c) = self.config.lock() {
                    c.highlighter.color = col;
                    if c.sync_colors {
                        c.laser.color = col;
                        c.annotation.current_color = col;
                    }
                }
                self.notify_change();
            }
            return;
        }
        if rect_contains(make_rect(IX, 436.0, CW, 28.0), x, y) {
            if let Ok(mut c) = self.config.lock() {
                c.sync_colors = !c.sync_colors;
                if c.sync_colors {
                    c.laser.color = c.highlighter.color;
                    c.annotation.current_color = c.highlighter.color;
                }
            }
            self.notify_change();
        }
    }

    fn handle_laser_click(&mut self, x: f32, y: f32) {
        let (is_synced, preset_count, init_col) = self
            .config
            .lock()
            .map(|c| (c.sync_colors, c.annotation.color_presets.len(), c.laser.color))
            .unwrap_or((true, 0, [1.0, 1.0, 1.0]));
        if is_synced {
            return;
        }
        if let Some(idx) = Self::hit_swatch_index(x, y, IX, 320.0, 32.0, 12.0, preset_count) {
            if let Ok(mut c) = self.config.lock() {
                c.laser.color = c.annotation.color_presets[idx];
            }
            self.notify_change();
            return;
        }
        if rect_contains(make_rect(IX + 8.0 * 44.0 + 4.0, 320.0, 112.0, 32.0), x, y) {
            if let Some(col) = open_system_color_picker(self.hwnd, init_col) {
                if let Ok(mut c) = self.config.lock() {
                    c.laser.color = col;
                }
                self.notify_change();
            }
        }
    }

    fn handle_annotation_click(&mut self, x: f32, y: f32) {
        if (120.0..=150.0).contains(&y) {
            if (IX..=IX + COL_W).contains(&x) {
                if let Ok(mut c) = self.config.lock() {
                    c.annotation.show_toolbar = !c.annotation.show_toolbar;
                }
                self.notify_change();
                return;
            }
            if (COL2_X..=COL2_X + COL_W).contains(&x) {
                if let Ok(mut c) = self.config.lock() {
                    c.annotation.sync_tool_settings = !c.annotation.sync_tool_settings;
                    let tool_key = c.annotation.selected_tool.clone();
                    if !c.annotation.sync_tool_settings {
                        c.annotation.load_tool_settings(&tool_key);
                    } else {
                        c.annotation.save_tool_settings(&tool_key);
                    }
                }
                self.notify_change();
                return;
            }
        }

        for (f_idx, &fam) in FONT_FAMILIES.iter().enumerate() {
            if rect_contains(make_rect(IX + f_idx as f32 * 140.0, 380.0, 132.0, 28.0), x, y) {
                if let Ok(mut c) = self.config.lock() {
                    c.annotation.font_family = fam.to_string();
                }
                self.notify_change();
                return;
            }
        }

        let (is_synced, preset_count, init_col) = self
            .config
            .lock()
            .map(|c| (c.sync_colors, c.annotation.color_presets.len(), c.annotation.current_color))
            .unwrap_or((true, 0, [1.0, 1.0, 1.0]));
        if !is_synced {
            if let Some(idx) = Self::hit_swatch_index(x, y, COL2_X, 444.0, 26.0, 7.0, preset_count) {
                if let Ok(mut c) = self.config.lock() {
                    c.annotation.invert_color = false;
                    c.annotation.current_color = c.annotation.color_presets[idx];
                }
                self.notify_change();
                return;
            }
            if rect_contains(make_rect(COL2_X + 264.0, 444.0, 72.0, 26.0), x, y) {
                if let Some(col) = open_system_color_picker(self.hwnd, init_col) {
                    if let Ok(mut c) = self.config.lock() {
                        c.annotation.invert_color = false;
                        c.annotation.current_color = col;
                    }
                    self.notify_change();
                }
                return;
            }
        }

        let emoji_count = self.config.lock().map(|c| c.annotation.custom_emojis.len().min(9)).unwrap_or(0);
        if let Some(idx) = Self::hit_swatch_index(x, y, IX, EMOJI_ROW_Y, EMOJI_SLOT_SIZE, EMOJI_SLOT_GAP, emoji_count) {
            if let Ok(mut c) = self.config.lock() {
                c.annotation.selected_emoji = c.annotation.custom_emojis[idx].clone();
            }
            self.notify_change();
            return;
        }
        if rect_contains(make_rect(ADD_EMOJI_X, EMOJI_ROW_Y + 2.0, ADD_EMOJI_W, 28.0), x, y) {
            self.add_emoji_from_input();
            return;
        }

        for &(mode, _, bx, bw) in &EMOJI_STYLE_BTNS {
            if rect_contains(make_rect(bx, EMOJI_STYLE_Y, bw, EMOJI_STYLE_H), x, y) {
                let (style, filled) = mode.to_config_pair();
                if let Ok(mut c) = self.config.lock() {
                    c.annotation.emoji_style = style.to_string();
                    c.annotation.emoji_filled = filled;
                }
                self.notify_change();
                return;
            }
        }
    }

    fn handle_osd_click(&mut self, x: f32, y: f32) {
        if rect_contains(make_rect(IX, 120.0, CW, 28.0), x, y) {
            if let Ok(mut c) = self.config.lock() {
                c.osd.enabled = !c.osd.enabled;
            }
            self.notify_change();
            return;
        }

        let preset_count = self.config.lock().map(|c| c.annotation.color_presets.len()).unwrap_or(0);
        let swatch_count = 1 + preset_count;
        if let Some(slot) = Self::hit_swatch_index(x, y, IX, 360.0, 32.0, 8.0, swatch_count) {
            if let Ok(mut c) = self.config.lock() {
                let col = if slot == 0 {
                    OSD_DEFAULT_BG_RGB
                } else {
                    c.annotation.color_presets[slot - 1]
                };
                c.osd.bg_color[0] = col[0];
                c.osd.bg_color[1] = col[1];
                c.osd.bg_color[2] = col[2];
            }
            self.notify_change();
            return;
        }
        if rect_contains(make_rect(IX + swatch_count as f32 * 40.0 + 8.0, 360.0, 116.0, 32.0), x, y) {
            let init = self
                .config
                .lock()
                .map(|c| [c.osd.bg_color[0], c.osd.bg_color[1], c.osd.bg_color[2]])
                .unwrap_or(OSD_DEFAULT_BG_RGB);
            if let Some(col) = open_system_color_picker(self.hwnd, init) {
                if let Ok(mut c) = self.config.lock() {
                    c.osd.bg_color[0] = col[0];
                    c.osd.bg_color[1] = col[1];
                    c.osd.bg_color[2] = col[2];
                }
                self.notify_change();
            }
            return;
        }

        for (idx, (key, _)) in OSD_POSITIONS.iter().enumerate() {
            let col = (idx % 3) as f32;
            let row = (idx / 3) as f32;
            if rect_contains(make_rect(IX + col * 100.0, 460.0 + row * 40.0, 92.0, 32.0), x, y) {
                if let Ok(mut c) = self.config.lock() {
                    c.osd.position = (*key).to_string();
                }
                self.notify_change();
                return;
            }
        }

        for (idx, (key, _)) in self.cached_monitors.clone().into_iter().enumerate().take(6) {
            let col = (idx % 2) as f32;
            let row = (idx / 2) as f32;
            if rect_contains(make_rect(368.0 + col * 188.0, 504.0 + row * 40.0, 180.0, 32.0), x, y) {
                if let Ok(mut c) = self.config.lock() {
                    c.osd.monitor = key;
                }
                self.notify_change();
                return;
            }
        }
    }

    pub fn handle_mouse_move(&mut self, x: f32, y: f32) {
        if let Some(slider_id) = self.is_dragging_slider {
            for sp in Self::tab_sliders(self.active_tab) {
                if sp.id == slider_id {
                    self.update_slider_from_mouse(slider_id, x, sp.x, sp.w);
                    break;
                }
            }
            return;
        }

        let new_hover = self.hit_test_hover(x, y);
        if new_hover != self.hover_target {
            self.hover_target = new_hover;
            self.trigger_repaint();
        }
    }

    pub fn handle_right_click(&mut self, x: f32, y: f32) {
        let (is_synced, presets) = self
            .config
            .lock()
            .map(|c| (c.sync_colors, c.annotation.color_presets.clone()))
            .unwrap_or((true, Vec::new()));

        type ApplySwatchFn = fn(&mut AppConfig, [f32; 3]);
        let (preset_idx, apply_fn): (Option<usize>, ApplySwatchFn) = match self.active_tab {
            SettingsTab::Highlighter => (
                Self::hit_swatch_index(x, y, IX, 388.0, 32.0, 12.0, presets.len()),
                |c, col| {
                    c.highlighter.color = col;
                    if c.sync_colors {
                        c.laser.color = col;
                        c.annotation.current_color = col;
                    }
                },
            ),
            SettingsTab::Laser if !is_synced => (
                Self::hit_swatch_index(x, y, IX, 320.0, 32.0, 12.0, presets.len()),
                |c, col| c.laser.color = col,
            ),
            SettingsTab::Annotation => {
                if !is_synced {
                    if let Some(idx) = Self::hit_swatch_index(x, y, COL2_X, 444.0, 26.0, 7.0, presets.len()) {
                        if let Some(new_col) = open_system_color_picker(self.hwnd, presets[idx]) {
                            if let Ok(mut c) = self.config.lock() {
                                c.annotation.color_presets[idx] = new_col;
                                c.annotation.invert_color = false;
                                c.annotation.current_color = new_col;
                            }
                            self.notify_change();
                        }
                        return;
                    }
                }
                let emoji_count = self.config.lock().map(|c| c.annotation.custom_emojis.len().min(9)).unwrap_or(0);
                if let Some(idx) = Self::hit_swatch_index(x, y, IX, EMOJI_ROW_Y, EMOJI_SLOT_SIZE, EMOJI_SLOT_GAP, emoji_count) {
                    if let Ok(mut c) = self.config.lock() {
                        if c.annotation.custom_emojis.len() > 1 && idx < c.annotation.custom_emojis.len() {
                            let removed = c.annotation.custom_emojis.remove(idx);
                            if c.annotation.selected_emoji == removed {
                                c.annotation.selected_emoji = c.annotation.custom_emojis[0].clone();
                            }
                        }
                    }
                    self.notify_change();
                }
                return;
            }
            SettingsTab::Osd => (
                Self::hit_swatch_index(x, y, IX, 360.0, 32.0, 8.0, 1 + presets.len())
                    .and_then(|slot| (slot > 0).then_some(slot - 1)),
                |c, col| {
                    c.osd.bg_color[0] = col[0];
                    c.osd.bg_color[1] = col[1];
                    c.osd.bg_color[2] = col[2];
                },
            ),
            _ => return,
        };

        if let Some(idx) = preset_idx {
            if let Some(new_col) = open_system_color_picker(self.hwnd, presets[idx]) {
                if let Ok(mut c) = self.config.lock() {
                    if idx < c.annotation.color_presets.len() {
                        c.annotation.color_presets[idx] = new_col;
                    }
                    apply_fn(&mut c, new_col);
                }
                self.notify_change();
            }
        }
    }

    pub fn handle_mouse_up(&mut self) {
        self.is_dragging_slider = None;
    }

    fn update_slider_from_mouse(&mut self, id: usize, mouse_x: f32, start_x: f32, width: f32) {
        let frac = ((mouse_x - start_x) / width.max(1.0)).clamp(0.0, 1.0);
        if let Ok(mut c) = self.config.lock() {
            if let Some(spec) = Self::slider_spec(id, &c) {
                let mut val = spec.min + frac * (spec.max - spec.min);
                val = if spec.decimals == 0 {
                    val.round()
                } else {
                    (val * 10.0).round() / 10.0
                };
                Self::set_slider_value(id, &mut c, val);
            }
        }
        self.notify_change();
    }

    fn notify_change(&mut self) {
        self.has_unapplied_changes = true;
        if let Some(ref cb) = self.on_change {
            cb();
        }
        self.trigger_repaint();
    }

    fn trigger_repaint(&self) {
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, FALSE);
        }
    }
}

unsafe extern "system" fn settings_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    #[allow(static_mut_refs)]
    let settings = match SETTINGS_INSTANCE {
        Some(ref mut s) => s,
        None => return DefWindowProcW(hwnd, msg, wparam, lparam),
    };

    match msg {
        WM_ERASEBKGND => LRESULT(1),

        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as _);
            let _ = SetTextColor(hdc, COLORREF(settings.edit_text_colorref));
            let _ = SetBkColor(hdc, COLORREF(settings.edit_bg_colorref));
            LRESULT(settings.edit_bg_brush.0 as _)
        }

        WM_COMMAND => {
            let ctrl_id = wparam.0 & 0xFFFF;
            let notify_code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if ctrl_id == CTRL_EDIT_SLIDER && notify_code == EN_KILLFOCUS {
                settings.commit_slider_edit();
            }
            LRESULT(0)
        }

        WM_DISPLAYCHANGE => {
            settings.cached_monitors = SettingsWindow::build_monitor_options();
            if settings.active_tab == SettingsTab::Osd {
                settings.trigger_repaint();
            }
            LRESULT(0)
        }

        WM_SIZE => {
            let _ = settings.create_render_target();
            settings.update_tab_visibility();
            LRESULT(0)
        }

        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut ps);
            let _ = settings.render();
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }

        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let _ = SetCapture(hwnd);
            settings.handle_mouse_down(x, y);
            LRESULT(0)
        }

        WM_RBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            settings.handle_right_click(x, y);
            LRESULT(0)
        }

        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            settings.handle_mouse_move(x, y);
            LRESULT(0)
        }

        WM_LBUTTONUP => {
            let _ = ReleaseCapture();
            settings.handle_mouse_up();
            LRESULT(0)
        }

        WM_KEYDOWN => {
            if wparam.0 == VK_ESCAPE.0 as usize {
                settings.cancel_changes();
            }
            LRESULT(0)
        }

        WM_CLOSE => {
            settings.cancel_changes();
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_conversion_roundtrip() {
        let test_colors: [[f32; 3]; 5] = [
            [1.0, 0.0, 0.0],
            [0.22, 0.85, 0.35],
            [0.25, 0.55, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0],
        ];

        for &c in &test_colors {
            let r_u8 = (c[0] * 255.0).round().clamp(0.0, 255.0) as u32;
            let g_u8 = (c[1] * 255.0).round().clamp(0.0, 255.0) as u32;
            let b_u8 = (c[2] * 255.0).round().clamp(0.0, 255.0) as u32;
            let colorref = COLORREF(r_u8 | (g_u8 << 8) | (b_u8 << 16));

            let res = colorref.0;
            let r = (res & 0xFF) as f32 / 255.0;
            let g = ((res >> 8) & 0xFF) as f32 / 255.0;
            let b = ((res >> 16) & 0xFF) as f32 / 255.0;

            assert!((r - c[0]).abs() < 0.01);
            assert!((g - c[1]).abs() < 0.01);
            assert!((b - c[2]).abs() < 0.01);
        }
    }

    #[test]
    fn test_swatch_sync_logic() {
        let mut cfg = AppConfig {
            sync_colors: true,
            ..Default::default()
        };

        let new_col = [0.15, 0.85, 0.95];
        cfg.annotation.color_presets[0] = new_col;
        cfg.highlighter.color = new_col;
        if cfg.sync_colors {
            cfg.laser.color = new_col;
            cfg.annotation.current_color = new_col;
        }

        assert_eq!(cfg.highlighter.color, new_col);
        assert_eq!(cfg.laser.color, new_col);
        assert_eq!(cfg.annotation.current_color, new_col);
        assert_eq!(cfg.annotation.color_presets[0], new_col);

        cfg.sync_colors = false;
        let laser_col = [0.95, 0.25, 0.25];
        cfg.laser.color = laser_col;

        assert_eq!(cfg.highlighter.color, new_col);
        assert_eq!(cfg.laser.color, laser_col);
        assert_eq!(cfg.annotation.current_color, new_col);
    }

    #[test]
    fn test_slider_percentage_mapping() {
        let min_w: f32 = 1.0;
        let max_w: f32 = 35.0;
        let frac: f32 = 0.5;
        let stroke_w: f32 = min_w + frac * (max_w - min_w);
        assert!((stroke_w - 18.0f32).abs() < 0.001);

        let toolbar_opacity_frac: f32 = 0.5;
        let opacity: f32 = 0.40 + toolbar_opacity_frac * 0.60;
        assert!((opacity - 0.70f32).abs() < 0.001);
    }

    #[test]
    fn test_custom_emojis_cap_and_delete() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.annotation.custom_emojis.len(), 9);
        assert!(cfg.annotation.custom_emojis.len() >= 9);

        let removed = cfg.annotation.custom_emojis.remove(2);
        assert_eq!(cfg.annotation.custom_emojis.len(), 8);
        assert_eq!(removed, "✔️");

        let new_emoji = "🎉".to_string();
        if cfg.annotation.custom_emojis.len() < 9 {
            cfg.annotation.custom_emojis.push(new_emoji.clone());
            cfg.annotation.selected_emoji = new_emoji;
        }
        assert_eq!(cfg.annotation.custom_emojis.len(), 9);
        assert_eq!(cfg.annotation.selected_emoji, "🎉");
        assert!(cfg.annotation.custom_emojis.contains(&"🎉".to_string()));
    }

    #[test]
    fn test_annotation_new_config_options() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.annotation.dash_length, 3.0);
        assert_eq!(cfg.annotation.emoji_style, "flat");
        assert!(cfg.annotation.emoji_filled);
    }

    #[test]
    fn test_settings_apply_and_cancel_logic() {
        let original_cfg = AppConfig::default();
        let mut saved_cfg = original_cfg.clone();
        let mut working_cfg = original_cfg.clone();

        working_cfg.annotation.dash_length = 7.5;
        working_cfg.highlighter.size = 85.0;
        let mut has_unapplied_changes = true;

        if has_unapplied_changes {
            working_cfg = saved_cfg.clone();
            has_unapplied_changes = false;
        }
        assert_eq!(working_cfg.annotation.dash_length, original_cfg.annotation.dash_length);
        assert_eq!(working_cfg.highlighter.size, original_cfg.highlighter.size);
        assert!(!has_unapplied_changes);

        working_cfg.annotation.dash_length = 5.0;
        has_unapplied_changes = true;
        assert!(has_unapplied_changes);
        saved_cfg = working_cfg.clone();
        has_unapplied_changes = false;

        assert_eq!(saved_cfg.annotation.dash_length, 5.0);
        assert_eq!(working_cfg.annotation.dash_length, 5.0);
        assert!(!has_unapplied_changes);
    }

    #[test]
    fn test_emoji_style_mode_mapping() {
        for mode in [EmojiStyleMode::Color, EmojiStyleMode::Flat, EmojiStyleMode::Outlined] {
            let (style, filled) = mode.to_config_pair();
            assert_eq!(EmojiStyleMode::from_config(style, filled), mode);
        }
        assert_eq!(EmojiStyleMode::from_config("color", false), EmojiStyleMode::Color);
        assert_eq!(EmojiStyleMode::from_config("flat", true), EmojiStyleMode::Flat);
        assert_eq!(EmojiStyleMode::from_config("flat", false), EmojiStyleMode::Outlined);
    }

    #[test]
    fn test_slider_numeric_input_parsing_and_setters() {
        assert_eq!(parse_slider_input("42.5 px", 10.0, 100.0), Some(42.5));
        assert_eq!(parse_slider_input("150", 10.0, 100.0), Some(100.0));
        assert_eq!(parse_slider_input("-5%", 10.0, 100.0), Some(10.0));
        assert_eq!(parse_slider_input("abc", 10.0, 100.0), None);

        let mut cfg = AppConfig::default();
        SettingsWindow::set_slider_value(35, &mut cfg, 60.0);
        assert!((cfg.osd.bg_color[3] - 0.60).abs() < 0.001);

        SettingsWindow::set_slider_value(36, &mut cfg, 48.0);
        assert!((cfg.osd.edge_offset - 48.0).abs() < 0.001);
    }
}
