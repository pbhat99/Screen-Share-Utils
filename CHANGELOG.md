# Changelog

All notable changes to **ScreenTools** will be documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v0.13.0] - 2026-12-20
### Added
- **Shared Futuristic Snipped-Rectangle UI Theme (`src/ui_theme.rs`)**:
  - Introduced reusable top-right and bottom-left chamfered (45° snipped) rectangle geometry across buttons, sliders, tabs, switches, flyouts, color swatches, value boxes, and cards in both the floating drawing panel and Settings window.
  - Added dual UI theme palettes (`AppConfig::ui_theme`): default **Amber Navy** (`#0E1733` deep navy ramp + `#F98603` amber accent) and **Monochrome** (black & white), switchable via a split-diagonal icon button placed just before **Reset defaults** in Settings (updates both Settings and floating drawing panel live).
  - Added a reusable Direct2D `BrushCache`, cached floating toolbar icon geometries (`Burn`, `Undo`, `Redo`, `Eye`), and cached OSD text-width measurements.
### Changed
- **Cleaner Emoji Stamps Settings Section**:
  - Replaced the separate **Style** (`Flat (single)` / `Multicolor`) and **Silhouette** (`Filled` / `Hollow outline`) toggles with three clear **Stamp style** buttons: **Color**, **Flat**, and **Outlined**.
  - Updated all 9 emoji stamp tiles directly to preview **Color**, **Flat**, or **Outlined** live (with a light backing plate automatically when a dark drawing color is selected for monochrome styles) alongside a concise one-line mode note.
- **Unslopped Interface Copy, Icons & Typography**:
  - Removed emoji decorators from floating toolbar slider labels (`Soft`, `Opac`, `Size` with right-aligned tabular `%`) and Settings color headings (`color_names::get_color_name`).
  - Replaced unicode flyout arrows (`▾`) and footer status glyphs (`●`, `✓`) with crisp geometric vector carets, diamonds, and checkmarks.
  - Standardized 4px spacing alignment, sentence-case labels, and regular font weight on all slider names, toggles, tabs, pills, and numeric readouts.
- **Performance & Code Cleanup**:
  - Removed synchronous config disk writes during Settings slider drags and control clicks (Settings now persists cleanly once on **Apply**).
  - Cached enumerated monitors in Settings (refreshed on open, OSD tab selection, and `WM_DISPLAYCHANGE`) and stopped calling `update_tab_visibility()` inside `WM_PAINT`.
  - Gated `WM_TIMER` OSD repaints so static badges no longer trigger 30 FPS redraws during their stay duration.
  - Optimized live effect backdrop uploads in `D2DRenderer::refresh_live_effect_backdrop` to upload only the changed dirty row span to the GPU.
  - Properly managed and freed Win32 `HBRUSH`/`HFONT` resources in `SettingsWindow::drop` and resolved Clippy errors/warnings across `src/`.

## [v0.12.0] - 2026-11-12
### Added
- **Single-Instance Enforcement & Persistent Config Path**:
  - Added a per-session named mutex (`Local\ScreenToolsSingleInstanceMutex`) at startup so only one instance of ScreenTools runs at a time.
  - Resolved `screen_tools_config.json` relative to the executable directory and preserved dragged floating panel coordinates across tool switches, Settings actions, and restarts.
- **Live Dynamic Backdrop for Invert, Burn & Dodge**:
  - Incremental dirty-region screen capture (`refresh_live_effect_backdrop`) dynamically updates **Invert**, **Burn**, and **Dodge** annotations when underlying screen content changes (scrolling, window movement, animations, or app switches).
  - Overlapping **Burn** and **Dodge** strokes progressively accumulate/pile up via an incremental GPU accumulation bitmap and `DESTINATION_IN` mask compositing.
- **3-Button-Per-Row Floating Drawing Panel Layout (`128 × 270 px`)**:
  - **Row 1**: `Pen / Text` toggle — `Burn / Dodge` toggle — `Eraser / Transform` toggle (each toggle independently remembers its last state when switching to other tools).
  - **Row 2**: `Shapes` (3×3 flyout on 1st click) — `Emoji` (3×3 flyout) — `Color / Invert` (3×3 flyout with fixed center **Invert**).
  - **Sliders**: Wider `116 px` rounded-edge pill sliders (no circular thumb dots) ordered **Softness** (`🌫`, 1st) → **Opacity** (`💧`) → **Size** (`📏`).
  - **Row 4**: `Undo` (75% open arc arrow) — `Redo` (75% open arc arrow) — `Clear`.
  - **Row 5**: `Hide/Show Annotations` (`👁` acts as lock/unlock: hiding drawings releases mouse input back to the OS and disables all drawing buttons, flyouts, sliders, and undo/redo/clear while keeping panel drag, Eye unlock, Settings, and Exit active) — `Settings` (`⚙` opens Settings window directly) — `Exit` (`✕`).
- **Per-Tool Size, Opacity & Softness with Cross-Tool Sync Toggle**:
  - Each drawing tool independently remembers its own Stroke Size, Opacity, and Edge Softness (`CLSID_D2D1GaussianBlur` for `Freehand`, `Burn`, `Dodge`).
  - Added a **Sync Tool Size / Opacity / Softness** toggle (default OFF) in Settings → Annotation.
- **Editable Slider Values & Expanded Keystroke OSD Settings**:
  - Every slider in the Settings window now includes an interactive numeric input box (click any value to type an exact number, press `Enter` or click elsewhere to commit, `Esc` to cancel).
  - Added **Keystroke OSD** Background Color swatches + custom color picker, Background Opacity slider, 3×3 Screen Position alignment grid, Screen Edge Offset slider (`0–200 px`), Target Monitor selector (`Active (Cursor)`, `Primary Display`, or individual enumerated monitors), dynamic OSD badge font sizing, and luminance-aware text contrast.
### Changed
- **Flat, Borderless Buttons & Multi-Monitor Flyouts**:
  - Removed button outlines and avoided gradients across panel buttons; anchored Row 2 flyouts neatly next to the panel within the active monitor work area.
  - Replaced slider circular thumb dots with pure rounded-edge pill bars across both the floating panel and Settings window.
  - Reduced default `color_presets` from 9 to 8 outer presets (automatically migrating legacy 9-swatch configs by removing index 4).
- **Cleaner, Eyes-Friendly Settings Layout**:
  - Switched slider names, toggle labels, value boxes, and pill buttons to regular (non-bold) font weight with a calmer slate palette and paired 2-column slider sections.
### Removed
- **Static Settings Live Preview Cards**:
  - Removed the redundant static preview boxes from Highlighter, Laser Pointer, and Keystroke OSD settings tabs since live changes render directly in the active tools.

## [v0.11.1] - 2026-11-12
### Added
- **Apply and Cancel Buttons for Settings Window**:
  - Added a dedicated bottom footer action bar in the Settings Window with styled **Apply** and **Cancel** buttons.
  - Live status indicator displaying pending unsaved changes or applied status.
  - **Apply** persists pending modifications to `config.json` and updates the base snapshot.
  - **Cancel** (and window `WM_CLOSE` or `Escape` key) reverts all live settings back to the initial saved state and closes the dialog.
### Fixed
- **Emoji Rotation Support**:
  - `Shape::Emoji` now tracks `rotation_rad` and renders through a full 2D affine scale + rotation matrix around its position in both single-color and multicolor modes.
  - Rotating an emoji with the Transform tool smoothly rotates the glyph at any angle.
- **Bounding Box Shape & Aspect Ratio Invariance on Rotation**:
  - Implemented `OrientedBoundingBox` for selections, ensuring rotated shapes (rectangles, text, emojis) retain their true, unchanging width, height, and aspect ratio.
  - Resolved double-rotation and AABB expansion artifacts during and after rotation dragging.
  - Handle hit-testing transforms cursor coordinates into the local unrotated frame for pixel-accurate handle interaction at all rotation angles.

## [v0.11.0] - 2026-11-09
### Added
- **Text Shape Rotation Support**:
  - `Shape::Text` now supports full 2D affine matrix rotation around its center point when manipulated with the Transform tool.
  - Rotated text hit-testing and bounding boxes accurately align with rotated coordinates.
- **Visual Bounding Box Rotation During Drag**:
  - The transform selection box, dotted outline, rotation stem, and all 8 scale handles rotate dynamically in real time as the user drags the rotation handle.
  - Resets to the updated axis-aligned bounding box automatically upon mouse release (`WM_LBUTTONUP`).
- **Dashed Line Hyphen Width Setting**:
  - Added Slider 26 to the Annotation settings panel: "Dashed Line Hyphen Width (0.0 = Round Dots)" with configurable length from `0.0` to `10.0 px`.
  - Direct2D dashed stroke styles update dynamically in real time for dashed lines, dashed rectangles, and transform cues.
- **Flat Emoji & Silhouette Mode Settings**:
  - Added "Emoji Style" option: `Flat (Single Color)` (default) vs `Multicolor`. Flat emojis adopt the active drawing color.
  - Added "Emoji Silhouette" option: `Filled` (default) vs `Hollow (Outline)` with punched-out transparent interior outlines.
### Changed
- **Keystroke OSD Shift Display Formatting**:
  - Shift-modified keystrokes now display in `"F (shift+f)"` format (e.g., `"A (shift+a)"`, `"! (shift+1)"`, `"? (shift+/)"`) with single space and lowercase inner representation.
  - Standalone "Shift" badge seamlessly upgrades to the formatted chord badge without redundant `"Shift + "` prefixes.
### Fixed
- **Emoji Opacity Blending**:
  - Resolved DirectWrite color font glyph palette bypass by rendering emoji stamps inside Direct2D hardware layers (`PushLayer` / `PopLayer` with `D2D1_LAYER_PARAMETERS1`), ensuring stroke opacity sliders properly apply to both multicolor and flat emoji stamps.
- **Settings UI Layout & Vertical Fit**:
  - Expanded settings window height to 800px and adjusted card spacing to cleanly accommodate all new sliders, color swatches, emoji controls, and silhouette pills.

## [v0.10.0] - 2026-11-09
### Added
- **Multi-Selection & Box Marquee (`ActiveTool::Transform`)**:
  - Dragging on empty canvas creates an interactive marquee selection box (translucent cyan fill with dotted outline) selecting all intersected shapes upon mouse release.
  - Holding `Ctrl` or `Shift` while clicking shapes or dragging a marquee toggles and appends to the current multi-selection set.
  - Unified selection bounding box encompassing all selected shapes across multiple monitors and virtual displays.
  - Pressing `Delete` or `Backspace` deletes all currently selected shapes in a single atomic undoable action.
- **8 Interactive Scale Handles with Opposite-Anchor Scaling**:
  - 4 corner scale handles plus 4 edge midpoint handles around the selection bounding box.
  - Dragging any handle scales all selected shapes relative to the opposite anchor corner or edge.
  - Holding `Shift` during scaling constrains aspect ratio uniformly.
- **Rotation Handle with Angle Snapping**:
  - Protruding circular handle with stem line positioned 24px above top center of selection.
  - Dragging rotates all selected shapes smoothly around the selection center point.
  - Holding `Shift` snaps rotation to $15^\circ$ ($\pi / 12$) angular increments.
- **Contextual Win32 Transform Cursors**:
  - Real-time cursor feedback in `WM_SETCURSOR`: `IDC_HAND` for rotation, `IDC_SIZENWSE` and `IDC_SIZENESW` for diagonal scaling, `IDC_SIZENS` and `IDC_SIZEWE` for axial scaling, and `IDC_SIZEALL` for 4-way translation.
- **Zero-Drift Transform Engine & Undo Integrity**:
  - Snapshot-based transform updates eliminating cumulative floating-point drift during continuous drag motions.
  - Full single-step undo (`Ctrl+Z`) and redo (`Ctrl+Y`) for all transform, move, scale, rotate, and delete operations.
  - Pressing `Escape` or Right-Click during drag immediately cancels the active transform and restores original shape coordinates.

## [v0.9.0] - 2026-11-09
### Added
- **Text Tool (`ActiveTool::Text`)**:
  - Re-clicking the Pen button toggles to the Text tool, switching the icon dynamically to `FeatherIcon::Type`.
  - Left-clicking on the canvas creates an active text input box at that exact position with a live blinking caret bar and dashed frame.
  - Full keyboard typing support (`WM_CHAR` / `WM_KEYDOWN`) with Backspace deletion, Enter to commit, and Escape to cancel.
  - Text shapes are rendered crisp and clear via DirectWrite `CreateTextFormat` using customizable font families and sizes.
- **Transform Tool (`ActiveTool::Transform`)**:
  - Re-clicking the Eraser button toggles to the Transform tool, switching the icon dynamically to `FeatherIcon::Move`.
  - Move annotations, text blocks, and emoji stamps across monitors and virtual desktop screens seamlessly with `translate(dx, dy)`.
  - Real-time hover and selection highlight featuring a dashed neon cyan bounding box with 4 corner anchor handles.
  - All object moves are fully recorded in the undo stack (`undo` / `redo`).
- **Text Tool Font Family & Size Settings**:
  - Added font family pill selector ("Segoe UI", "Arial", "Consolas", "Segoe Script", "Times New Roman") in the Settings UI Annotation tab.
  - Added Font Size slider (12 px .. 72 px) for precise typography scaling.

### Changed
- **Square 35x35px Toolbar Buttons**:
  - Resized all dual-column buttons to exactly $35 \times 35\text{px}$ square dimensions across all toolbar rows.
  - Adjusted overall panel height to 320.0px for balanced vertical proportions and clean spacing.
- **Vector Icons**:
  - Added pure Feather vector icons for `Type` (T text icon) and `Move` (4-way directional cross arrows).
- **Settings Window Layout**:
  - Scaled Settings window height to 750px to cleanly fit the new Typography controls alongside stroke dimensions, swatches, and custom emoji controls.

### Fixed
- **Toolbar Sliders Dragging & Responsiveness**:
  - Resolved slider input dropping by invoking Win32 `SetCapture(hwnd)` when slider dragging begins (`active_slider.is_some()`).
  - Sliders now smoothly track mouse motion across the entire desktop, even when drifting outside the 85px panel bounds.

## [v0.8.0] - 2026-11-09
### Added
- **Auto Screen-Boundary Flyout Positioning**:
  - Dynamically detects display width (`SM_CXSCREEN`) to flip emoji and color palette flyout grids to the left of the toolbar when near the right edge of the screen, preventing out-of-screen clipping.
- **Wavy Line Tool Sub-Mode**:
  - Added continuous sine wave drawing to the Straight Line tool (`line_wavy`), cycling through Solid -> Dotted -> Wavy -> Solid on repeated clicks.

### Changed
- **Compact Toolbar 85px Geometry**:
  - Symmetrically fitted buttons and slider tracks into the 85px wide floating control panel without altering vertical layout or panel height (300px).
  - Adjusted dual-column buttons to 35px width and slider tracks to 73px width with centered drag handle pill.
- **Flyout Re-Click Collapse**:
  - Clicking the Emoji or Color button while its flyout grid is open now cleanly collapses the expanded flyout.
- **Smooth Continuous Spatial-Phase Sine Waves**:
  - Replaced variable cycle jumping with constant spatial wavelength ($\lambda = 26.0\text{px}$) and cubic smoothstep entry/exit tapers.
  - Prevents wave jumping, jittering, or crest squashing when drawing lines or arrows of varying lengths.
- **Context Menu Hierarchy**:
  - Relocated `🎨 Drawing Panel` below the Presentation Modes divider in the system tray menu.
  - Automatically grays out and disables (`MF_GRAYED | MF_DISABLED`) the panel toggle when in Mouse Highlighter or Laser Pointer modes.

### Removed
- **Tapered Drawing Pen**:
  - Completely removed tapered pen calligraphy mode to ensure clean, consistent stroke drawing across all resolutions.

## [v0.7.1] - 2026-11-07
### Changed
- **Shift Key OSD Display Enhancement**:
  - Alphabet keys with Shift now format as `Shift + f(F)` instead of raw capital letters.
  - Numbers and OEM symbols format with shifted equivalents (e.g. `1(!)`).
  - Standalone modifier tokens are replaced by full chords when followed immediately by combinations.
- **Persistent Write Panel Position & Selected Tool**:
  - Saved last floating toolbar `(toolbar_x, toolbar_y)` client coordinates upon drag release via Win32 capture.
  - Added `selected_tool` field to `AnnotationConfig`, persisting and restoring active tool across sessions and drawing mode toggles.
- **Wavy Sine Arrow Refinements**:
  - Re-engineered wavy arrow stem calculation with full integer sine periods and smooth quadratic easing at both ends.
  - Stem transitions directly into the razor-sharp chevron arrowhead notch without kinks or tilts.
- **Streamlined Tray Context Menu**:
  - Removed cluttered `🛠️ Drawing Tools` submenu.
  - Added direct toggle item `🎨 Drawing Panel` to show/hide the floating toolbar.

### Removed
- **Wipe Eraser Mode**:
  - Completely removed `wipe_at` and wipe mode toggles to ensure rock-solid stability and prevent application crashes.
  - Restored clean, high-performance object eraser mode.

## [v0.7.0] - 2026-11-07
### Added
- **Razor-Sharp Filled Arrowheads**:
  - Replaced overlapping line wing strokes with closed chevron arrowhead polygons filled with anti-aliasing.
  - The arrowhead tip is mathematically razor-sharp, with stems terminating at the chevron notch to prevent apex bleed-through.
- **Tapered Pen Sub-Mode**:
  - Re-clicking the Pen button toggles tapered calligraphy mode (`pen_tapered`).
  - Strokes dynamically taper to sharp points at both ends using Catmull-Rom spline width modulation ($\sin(\pi \cdot t)$).
- **Wipe Eraser Mode**:
  - Re-clicking the Eraser button toggles between Object Eraser and Wipe Eraser (`eraser_mode: "object" <-> "wipe"`).
  - Wipe mode continuously slices and clears freehand strokes and shapes directly under the cursor drag.
  - Displays a dedicated translucent red indicator with dotted circular boundary sized to the wipe radius.
- **Wavy Sine Arrow Sub-Mode**:
  - Re-clicking the Arrow button toggles wavy snake arrow mode (`arrow_wavy`), rendering an undulating sine wave stem leading into a razor-sharp apex.
- **Dotted Line Sub-Mode**:
  - Re-clicking the Line button toggles dotted line mode (`line_dotted`), rendering clean circular dots via custom Direct2D round dash styles.
- **Shift Key Geometric Constraints & Snapping**:
  - Holding Shift while drawing Line or Arrow snaps angles to 45° increments ($\pi / 4$).
  - Holding Shift while drawing Rectangle snaps rotation to 45° increments.
  - Holding Shift while drawing Ellipse constrains it to a perfect circle (`rx == ry`).
- **Toolbar Sub-Mode Visual Feedback**:
  - Dynamic Feather icon indicators for active sub-modes: Tapered Pen with nib flair, Wipe Eraser with wipe motion cues, Wavy Arrow with sine stem, and Dotted Line with 4 circular dots.

### Fixed
- **Shift Key Keystroke OSD Display**:
  - Removed erroneous chord suppression in `src/keystroke.rs`, enabling standalone Shift keypresses and chords like `Shift + Click` or `Shift + Key` to display reliably in the OSD badge overlay.

## [v0.6.0] - 2026-11-07
### Added
- **Feather Icons Aesthetic Toolbar**:
  - Implemented crisp vector path rendering inspired by Feather Icons (https://feathericons.com/) with uniform visual bounding box (18x18px) and round caps/joins.
  - Icons rendered: `edit-2` (Brush), `eraser`, `circle` (Round), `square` (Rectangle), `arrow-up-right` (Arrow), `minus` (Line), `rotate-ccw` (Undo), `rotate-cw` (Redo), `trash-2` (Clear), `x` (Exit), `help-circle` (2-step Confirm).
- **Mode-Matched Squircle System Tray Icons**:
  - Dynamically generated 32x32 superellipse (squircle) tray icons distinguished by mode:
    - **Highlighter Mode**: Golden amber squircle with luminous sun beacon glyph.
    - **Laser Mode**: Neon crimson squircle with electric lightning zap glyph.
    - **Drawing Mode**: Azure blue squircle with precision drawing pencil glyph.
  - Updates in real-time as the user switches or cycles presentation modes.
- **Topmost Settings Window with Canvas Click-Through**:
  - Added `WS_EX_TOPMOST` and dynamic layering to Settings Window, keeping it above fullscreen overlay drawings.
  - Added mouse hit-testing exclusion so hovering and clicking over Settings Window passes through cleanly without drawing marks underneath.

### Changed
- **Compact 75% Width Toolbar**:
  - Reduced floating write panel width from 140px to 105px (75% width) and height from 382px to 308px.
  - Minimized padding to tiny up the panel while keeping comfortable 44x32px click targets.
- **Set Current User Settings as Default**:
  - Config defaults updated in `src/config.rs`: Highlighter size 55px (opacity 50%, softness 1.0), Laser radius 5.0px, Annotation stroke width 6.0px (min 2.0px, max 50.0px, toolbar opacity 80%), and white color presets.

## [v0.5.2] - 2026-11-07
### Changed
- **Freehand Pen/Pencil Hardware Cursor**:
  - Bound custom 32x32 Pencil hardware cursor (`pen_cursor`) to Freehand drawing tool with graphite tip at `(0, 0)` matching the live preview dot.
- **Flyout Outside-Click Dismissal**:
  - Clicking anywhere outside open toolbar flyouts (emoji or color selector grids) cleanly dismisses the flyout without creating accidental marks or stamps on the canvas.
- **Toolbar Drag Safety Clamping**:
  - Clamped toolbar drag coordinates so the top bar handle cannot be pushed off-screen above the display boundary.
- **Dynamic Emoji Cursor Synchronization**:
  - Ensured hardware emoji cursor updates immediately whenever active emoji selection changes via the toolbar flyout.

## [v0.5.1] - 2026-11-07
### Fixed
- **Settings Page Color Selection & Swatch Edit**:
  - Corrected color swatch click and right-click Y-coordinate hit-testing in Highlighter tab (`352.0`) and Laser tab (`272.0`) to exactly align with rendered positions.
  - Enabled right-click color swatch editing (Windows Color Picker) across all tabs, ensuring swatches update and sync consistently.
- **Sync Color Across Modes Toggle**:
  - Fixed "Sync Color Across Modes" toggle button hit-testing region in Highlighter tab (`y = 392.0 .. 424.0`), restoring full interactive toggling between unified and per-mode color management.

## [v0.5.0] - 2026-11-07
### Added
- **Toggle Filled and Hollow Shapes on Re-click**:
  - Clicking the Ellipse / Circle icon again while active toggles between filled (`⬤`) and hollow (`⭕`).
  - Clicking the Rectangle / Box icon again while active toggles between filled (`⬛`) and hollow (`🔲`).
  - Full interior fill hit-testing support for filled shapes in Object Eraser mode.
- **Color Selector Button on Floating Toolbar (Line 5)**:
  - Toolbar Line 5 split into two side-by-side buttons:
    - Left: Emoji stamp selector displaying current active emoji and `▾` expander.
    - Right: Color swatch button displaying active drawing color dot and `▾` expander opening an interactive 3x3 swatches flyout.
- **Relative Emoji Stamp Scaling & Opacity**:
  - Emoji stamps now dynamically scale with the stroke size slider (`20.0 + size_pct * 70.0`) and inherit the active stroke opacity.
- **Direct2D Live Cursor Preview Matching Exact Size and Opacity**:
  - Live cursor preview dot matching the exact stroke width diameter, drawing color, and opacity with high-contrast dual ring and pinpoint center.
  - Live emoji cursor preview rendered via Direct2D color fonts matching the exact relative stamp size and opacity.
  - Precision crosshair (`IDC_CROSS`) hardware cursor active over canvas so the solid pointer never obscures the live preview.
- **Settings Custom Emoji Text Input (Max 9)**:
  - Added native Win32 `EDIT` input box styled for dark theme (`WM_CTLCOLOREDIT`) with `Segoe UI Emoji` font and placeholder cue banner.
  - Added `[+ Add Emoji]` button and `Enter` key shortcut to add custom emojis (capped at 9 slots).
  - Left-click to select active emoji stamp, right-click to delete any slot from the preset list.
  - Seamless synchronization across Settings UI, Floating Toolbar emoji flyout, and Tray right-click context menu.

### Changed
- **Pure Icon-Only Toolbar**:
  - Removed all text labels from toolbar buttons for a sleek, compact visual presentation.
  - Sliders display compact percentage indicators (`💧 80%`, `📏 25%`) without verbose text.
- **Grayed-Out Undo & Redo**:
  - Undo (`↶`) and Redo (`↷`) buttons automatically dim with reduced opacity and ignore clicks when history stacks are empty.
- **Floating Drawing Control Panel**:
  - Always-on-top interactive floating toolbar displayed exclusively during drawing mode.
  - Line-by-line 9-tier layout:
    - **Line 1**: Drag handle bar allowing seamless repositioning anywhere on screen with automatic display boundary clamping.
    - **Line 2**: Brush (Pen / Freehand) and Eraser tool toggle buttons.
    - **Line 3**: Round (Ellipse) and Rectangle shape tool buttons.
    - **Line 4**: Arrow and Line shape tool buttons.
    - **Line 5**: Selected emoji stamp button with drop-down expander (`▾`) opening an interactive flyout grid to quickly select any of the 12 preset emojis.
    - **Line 6**: Stroke opacity slider dynamically controlling transparency (5% to 100%) for future drawings, geometric shapes, and emoji stamps.
    - **Line 7**: Stroke size percentage slider (0% to 100%), dynamically mapped between user-configurable minimum and maximum stroke pixel widths.
    - **Line 8**: Dedicated Undo (`↶`) and Redo (`↷`) buttons.
    - **Line 9**: Clear (`🗑️`) and Exit (`✕`) buttons with two-step confirmation (`❓ Clear?` / `❓ Exit?`) to prevent accidental wipe or mode termination; exit seamlessly returns to highlighter mode.
  - Top-layer Z-ordering ensuring drawing strokes never paint over or obscure the toolbar.
  - Hover cursor hit-testing automatically showing standard pointer arrow over the toolbar instead of drawing cursors.
- **Horizontal Tabs Settings Window Redesign**:
  - Completely replaced vertical sidebar layout with sleek, centered horizontal top navigation tabs (`💡 Highlighter`, `⚡ Laser Pointer`, `✏️ Drawing & Tools`, `⌨️ Keystroke OSD`).
  - Top-right `↺ Reset Defaults` action button.
  - New drawing configuration controls in Settings:
    - Toggle to show/hide the floating control panel.
    - Floating control panel background opacity slider (40% to 100%).
    - Minimum stroke width slider (0.5 to 10.0 px).
    - Maximum stroke width slider (15.0 to 60.0 px).
    - Future stroke & emoji opacity slider (5% to 100%).

### Changed
- Drawing mode `WM_LBUTTONDOWN` and `WM_MOUSEMOVE` prioritize toolbar interaction before initiating canvas strokes.
- Canvas clicks automatically dismiss open emoji flyouts and reset pending toolbar confirmation states.

## [v0.3.0] - 2026-11-06
### Added
- Dynamic custom hardware cursors for drawing mode:
  - Custom Pen / Pencil cursor with precision tip for freehand, lines, arrows, rectangles, and ellipses.
  - Custom beveled Eraser cursor with bottom-left contact hotspot for object eraser mode.
  - Dynamic full-color Emoji stamp cursor rendered via Direct2D and DirectWrite color fonts matching the currently active emoji.
- Windows system color picker dialog (`ChooseColorW`) accessible by right-clicking any color swatch in Settings.
- Automatic human-readable color naming algorithm (`color_names` module) computing perceptual RGB distance to identify and display nearest named color and emoji.
- Dynamic color labels in tray context menu presets and settings UI showing auto-detected color name and hex tag.
- Color synchronization for swatches: updating any swatch syncs to all presentation modes when `sync_colors` is enabled.
- Visual disabled and locked state (reduced opacity and lock indicator banner) for Laser and Drawing color swatches when color synchronization is active.

### Changed
- Standardized color presets across Highlighter, Laser, and Drawing settings to use the unified customizable palette.

## [v0.2.0] - 2026-11-06
### Added
- Independent color configuration for each presentation mode (Highlighter, Laser, Drawing).
- Setting toggle `sync_colors` to synchronize colors across all tools or allow separate per-mode palettes.
- Context menu color picker dynamically targeting the active presentation mode when color sync is disabled.
- Persistent development guidelines in `GEMINI.md` enforcing SemVer (`v0.0.0`) and changelog maintenance.

### Removed
- Expanding click ripple effect and associated settings UI controls.

## [v0.1.0] - 2026-11-03
### Added
- Core multi-mode overlay engine with mouse cursor highlighter, laser pointer, and drawing tools.
- Low-latency 30 FPS rendering loop with Direct2D hardware acceleration.
- Automatic dark/light theme detection for Windows tray context menu.
- Keystroke HUD OSD badge display.
- Bezier smoothing for pen strokes and laser trail.

