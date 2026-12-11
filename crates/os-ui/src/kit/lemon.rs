// Copyright (C) 2026 ItsAlphaNeon
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Widget looks used by Skell plug-in editors: matte-black panels, neon-green accents and rounded-square controls; knobs stay
//! round. Every painter takes the same geometry as its Classic twin in `kit.rs`: the design changes the look,
//! never the layout. The views call the `DAW parts` below directly where they draw their own shapes.
// spec: ui/lemon-design.md

use std::f32::consts::PI;

use os_theme::design::lemon as brand;
use os_theme::{Color, Palette};

use super::{chevron, Dir, KnobLook, State};
use crate::{Canvas, Font, Rect};

/// Whether `t` draws the Lemon shapes.
pub fn on(t: &Palette) -> bool {
    t.style.lemon()
}

/// Corner radius of buttons and boxes.
pub fn r_btn(t: &Palette) -> f32 {
    t.style.radius
}

/// Corner radius of small parts.
pub fn r_small(t: &Palette) -> f32 {
    t.style.radius_small
}

/// Corner radius of panels and windows.
pub fn r_panel(t: &Palette) -> f32 {
    t.style.radius_panel
}

/// Hairline over a surface: a step toward the dark highlight.
pub fn hairline(base: Color) -> Color {
    base.mix(brand::DARK_HIGHLIGHT.with_alpha(base.a), 0.45)
}

/// A neutral face for a pointer state.
pub fn face(base: Color, st: State) -> Color {
    if st.pressed {
        base.shade(-0.06)
    } else if st.hover {
        base.mix(brand::DARK_HIGHLIGHT, 0.35)
    } else {
        base
    }
}

/// Text / glyph colour on a lemon face (the plugin editors' brand look).
pub fn ink_on_lemon() -> Color {
    brand::COLORED_DARK
}

/// Text / glyph colour on a lit face (`lit_in`) under the applied theme.
pub fn ink_on_lit(t: &Palette) -> Color {
    t.brand_lit(brand::COLORED_DARK)
}

/// Text colour that reads on `col` (dark on light faces, light on dark ones).
pub fn ink_on(col: Color) -> Color {
    if col.hsl().2 > 0.52 { brand::COLORED_DARK } else { Color::rgb(0xf4f4f4) }
}

/// Lit (lemon) face: a soft top-light gradient from the highlight to the main colour (the plugin editors' brand look).
pub fn lit(c: &mut Canvas, r: Rect, radius: f32, hover: bool) {
    let (top, bottom) = if hover { (brand::HIGHLIGHT, brand::MAIN.mix(brand::HIGHLIGHT, 0.35)) } else { (brand::HIGHLIGHT.mix(brand::MAIN, 0.45), brand::MAIN) };
    c.fill_rect_gradient(r, top, bottom, radius);
}

/// `lit` in the applied theme's highlight (`Palette::brand_lit`).
pub fn lit_in(c: &mut Canvas, t: &Palette, r: Rect, radius: f32, hover: bool) {
    let (h, m) = (t.brand_lit(brand::HIGHLIGHT), t.brand_lit(brand::MAIN));
    let (top, bottom) = if hover { (h, m.mix(h, 0.35)) } else { (h.mix(m, 0.45), m) };
    c.fill_rect_gradient(r, top, bottom, radius);
}

// ---------------------------------------------------------------- surfaces

/// A flat rounded panel.
pub fn panel(c: &mut Canvas, r: Rect, radius: f32, fill: Color) {
    c.fill_rrect(r, radius, fill);
}

/// A rounded panel with a 1 px outline.
pub fn outlined(c: &mut Canvas, r: Rect, radius: f32, line: Color, fill: Color) {
    c.fill_rrect(r, radius, line);
    c.fill_rrect(r.inset(1.0), (radius - 1.0).max(0.0), fill);
}

/// A display well (hint bar, monitors, time / tempo displays, number fields): darker rounded field.
pub fn well(c: &mut Canvas, t: &Palette, r: Rect, fill: Color) {
    outlined(c, r, r_btn(t).min(r.h / 2.0), fill.shade(-0.22), fill);
}

/// Raised panel: flat rounded fill.
pub fn raised(c: &mut Canvas, r: Rect, base: Color, radius: f32) {
    c.fill_rrect(r, radius.max(3.0), base);
}

// ---------------------------------------------------------------- buttons

/// Toolbar / caption button: rounded square; lemon when on or pressed; only an outline when not available.
pub fn button(c: &mut Canvas, t: &Palette, r: Rect, st: State) {
    let rr = r.inset(1.0);
    let rad = r_btn(t).min(rr.w / 2.0).min(rr.h / 2.0);
    if st.disabled && !(st.on || st.pressed) {
        c.stroke_rrect(rr, rad, 1.0, t.button.mix(t.toolbar, 0.4));
        return;
    }
    if st.on || st.pressed {
        lit_in(c, t, rr, rad, st.hover && st.on);
        return;
    }
    c.fill_rrect(rr, rad, face(t.button, st));
}

/// Small square push button (scroll arrows, spin buttons).
pub fn flat_button(c: &mut Canvas, t: &Palette, r: Rect, st: State) {
    let base = t.button.mix(t.scrollbar, 0.5);
    c.fill_rrect(r.inset(0.5), r_small(t), face(base, st));
}

pub fn arrow_button(c: &mut Canvas, t: &Palette, r: Rect, dir: Dir, st: State) {
    flat_button(c, t, r, st);
    let col = if st.hover { t.glyph } else { t.glyph.with_alpha(160) };
    chevron(c, r.cx().round(), r.cy().round(), 4.0, dir, col);
}

/// Dropdown combo: rounded dark field, text, a small down chevron.
pub fn combo(c: &mut Canvas, t: &Palette, r: Rect, text: &str, font: Font, st: State) {
    let base = t.sunken;
    outlined(c, r, r_btn(t).min(r.h / 2.0), base.shade(-0.2), face(base, st));
    let lh = c.line_height(font);
    c.text_clip(font, r.x + 6.0, (r.cy() - lh / 2.0).round(), r.w - 22.0, if st.hover { t.tx(0xffffff) } else { t.text }, text);
    chevron(c, r.right() - 10.0, r.cy(), 3.5, Dir::Down, if st.hover { t.brand_lit(brand::MAIN) } else { t.text_dim });
}

/// Number box with a spin mark.
pub fn value_box(c: &mut Canvas, t: &Palette, r: Rect, text: &str, font: Font, st: State) {
    let base = t.sunken;
    outlined(c, r, r_small(t).min(r.h / 2.0), base.shade(-0.2), face(base, st));
    let lh = c.line_height(font);
    c.text_right(font, r.right() - 9.0, (r.cy() - lh / 2.0).round(), if st.hover { t.glyph } else { t.text }, text);
    super::spin_mark(c, r.right() - 4.5, r.cy(), t.text_dim);
}

/// Segmented choice (PAT / SONG, tabs): a rounded square, lemon when chosen.
pub fn pill(c: &mut Canvas, t: &Palette, r: Rect, label: &str, font: Font, st: State) {
    let rad = r_btn(t).min(r.h / 2.0);
    if st.on {
        lit_in(c, t, r, rad, st.hover);
        c.text_center(font, r, t.pill_text, label);
    } else {
        if st.hover {
            c.fill_rrect(r, rad, t.button_hi);
        }
        c.text_center(font, r, if st.hover { t.glyph } else { t.text_dim }, label);
    }
}

// ---------------------------------------------------------------- toggles

/// Enable switch in place of the round LED (same centre and radius): a rounded square, lemon when on.
pub fn led(c: &mut Canvas, t: &Palette, cx: f32, cy: f32, radius: f32, st: State) {
    let h = radius - 0.5;
    let r = Rect::new(cx - h, cy - h, 2.0 * h, 2.0 * h);
    let rad = (radius * 0.45).max(2.0);
    let rim = if st.hover { t.brand_grey(brand::DARK_HIGHLIGHT).shade(0.15) } else { t.toolbar_line.shade(-0.2) };
    c.fill_rrect(r, rad, rim);
    let inner = r.inset(1.0);
    if st.on {
        c.fill_rect_gradient(inner, t.brand_led(brand::HIGHLIGHT), t.brand_led(brand::MAIN), rad - 1.0);
    } else {
        c.fill_rrect(inner, rad - 1.0, t.brand_led(brand::COLORED_DARK).mix(t.toolbar_line, 0.35));
    }
}

/// Selection frame: a rounded lemon outline.
pub fn focus_frame(c: &mut Canvas, t: &Palette, r: Rect, width: f32) {
    c.stroke_rrect(r, r_small(t), width.min(2.0), t.accent);
}

// ---------------------------------------------------------------- knobs and faders

/// Knobs stay round: a dark disc, a track ring, the value as a lemon arc and a light pointer.
#[allow(clippy::too_many_arguments)]
pub fn knob(c: &mut Canvas, t: &Palette, cx: f32, cy: f32, r: f32, value: f32, bipolar: bool, look: KnobLook, st: State) {
    let v = value.clamp(0.0, 1.0);
    let start = 0.75 * PI;
    let sweep = 1.5 * PI;
    let a = start + sweep * v;
    let (a0, a1) = if bipolar { (start + sweep / 2.0, a) } else { (start, a) };
    let span = (a1 - a0).abs();
    let off = st.disabled;
    let value_col = if off { t.brand_grey(brand::DARK_HIGHLIGHT) } else { t.brand_lit(brand::MAIN) };
    let track = t.toolbar_line.shade(-0.1);
    // Ring radius, ring width, disc radius.
    let (ring, w, disc) = match look {
        KnobLook::Mixer { halo, .. } => {
            c.fill_circle(cx, cy, halo, t.mixer_strip_dark);
            (halo - 2.0, (halo * 0.18).clamp(2.0, 3.0), r)
        }
        KnobLook::Row => (r - 0.8, 1.6, r - 2.6),
        _ => {
            let w = (r * 0.16).clamp(1.6, 2.6);
            (r - w / 2.0, w, r - w - 1.5)
        }
    };
    let show_arc = !matches!(look, KnobLook::Mixer { arc: false, .. });
    c.arc(cx, cy, ring, start, sweep, w, track);
    if show_arc && span > 0.01 {
        c.arc(cx, cy, ring, a0.min(a1), span, w, value_col);
    }
    let base = if st.hover && !off { Color::rgb(0x505050) } else { Color::rgb(0x454545) };
    c.fill_rect_gradient(Rect::new(cx - disc, cy - disc, 2.0 * disc, 2.0 * disc), base.shade(0.06), base.shade(-0.18), disc);
    let pc = if off { t.text_faint } else if st.hover { Color::rgb(0xffffff) } else { t.glyph };
    let (p0, p1) = (disc * 0.25, (disc - 1.5).max(1.0));
    c.line(cx + p0 * a.cos(), cy + p0 * a.sin(), cx + p1 * a.cos(), cy + p1 * a.sin(), (disc * 0.22).clamp(1.4, 2.2), pc);
}

/// Fader cap centred at (cx, cy) (same 14 x 23 footprint as Classic): rounded, with a centre line that turns
/// lemon when the track is selected.
pub fn fader_handle(c: &mut Canvas, t: &Palette, cx: f32, cy: f32, selected: bool, st: State) {
    let h = Rect::new(cx - 7.0, cy - 11.0, 14.0, 23.0);
    c.fill_rrect(h.outset(1.0), 5.0, Color::rgb(0x161616));
    let base = if st.hover || st.pressed { Color::rgb(0x6a6a6a) } else { Color::rgb(0x5c5c5c) };
    c.fill_rect_gradient(h, base.shade(0.08), base.shade(-0.25), 4.0);
    let line = if selected { t.brand_sel(brand::MAIN) } else { Color::rgb(0xdedede) };
    c.fill_rrect(Rect::new(h.x + 2.0, cy - 1.0, h.w - 4.0, 2.0), 1.0, line);
}

// ---------------------------------------------------------------- scrolling

pub fn scrollbar(c: &mut Canvas, t: &Palette, track: Rect, vertical: bool, pos: f32, view: f32, total: f32, st: State) {
    c.fill_rect(track, t.scrollbar);
    let len = if vertical { track.h } else { track.w };
    let (off, tl) = super::thumb(len, pos, view, total);
    let r = if vertical { Rect::new(track.x + 2.0, track.y + off + 1.0, track.w - 4.0, tl - 2.0) } else { Rect::new(track.x + off + 1.0, track.y + 2.0, tl - 2.0, track.h - 4.0) };
    c.fill_rrect(r, (r.w.min(r.h) / 2.0).max(0.0), super::scroll_thumb(t, st, super::high_visibility()));
}

/// The scroll bar thumb's own colour (`super::scroll_thumb` without high visibility).
pub fn scroll_thumb(t: &Palette, st: State) -> Color {
    let hi = t.brand_grey(brand::DARK_HIGHLIGHT);
    if st.pressed { hi.shade(0.15) } else if st.hover { hi } else { t.overview }
}

// ---------------------------------------------------------------- windows and popups

/// Outer frame + body of a floating window: rounded, 1 px outline, title-coloured body.
pub fn window(c: &mut Canvas, t: &Palette, r: Rect) {
    outlined(c, r, r_panel(t), t.window_border, t.window_title);
}

/// The client area well inside a floating window frame (rounded at the bottom like the window).
pub fn client(c: &mut Canvas, t: &Palette, r: Rect) {
    c.fill_rrect(r, (r_panel(t) - 3.0).max(2.0), t.window_border.mix(t.window_title, 0.3));
}

/// Popup / dropdown panel body (no shadow: it would paint outside the popup's damage rect).
pub fn popup(c: &mut Canvas, t: &Palette, r: Rect) {
    let rad = 6.0;
    outlined(c, r, rad, t.menu_pop_border, t.menu_pop);
}

/// Hovered row of a list or menu, centered with an even inset.
pub fn row_highlight(c: &mut Canvas, t: &Palette, r: Rect) {
    let band = Rect::new(r.x + 4.0, r.y + 1.5, r.w - 8.0, r.h - 3.0);
    c.fill_rrect(band, 4.0_f32.min(band.h / 2.0), t.menu_pop_hi);
}

/// Window button hover face (minimize / maximize / close).
pub fn window_button_hover(c: &mut Canvas, t: &Palette, b: Rect, close: bool) {
    c.fill_rrect(b, 4.0, if close { t.record.with_alpha(200) } else { t.button_hi });
}

// ---------------------------------------------------------------- DAW parts

/// Step button of the channel rack. `odd` = odd group of four, `dim` = past the pattern end, `playing` = the
/// step playing now.
#[allow(clippy::too_many_arguments)]
pub fn step(c: &mut Canvas, t: &Palette, r: Rect, on: bool, odd: bool, dim: bool, hover: bool, playing: bool) {
    let rad = r_small(t);
    let (a, b) = if dim { (t.step_dim_a, t.step_dim_b) } else { (t.step_a, t.step_b) };
    let off = if odd { b } else { a };
    let (main, high) = (t.brand_sel(brand::MAIN), t.brand_sel(brand::HIGHLIGHT));
    c.fill_rrect(r,rad,off.shade(-0.47));
    let mut face=r.inset(0.8);
    if on {face.y+=0.8;face.h=(face.h-0.8).max(0.);}
    let base=if on && dim {main.mix(off,0.48)} else if on {main} else {off};
    let top=if hover {base.mix(high,0.23)} else {base.shade(if on {0.09} else {0.16})};
    c.fill_rect_gradient(face,top,base.shade(if on {-0.08} else {-0.24}),rad);
    if face.w>5. && face.h>6. {
        c.line(face.x+2.,face.y+1.,face.right()-2.,face.y+1.,0.8,top.shade(0.24));
        c.line(face.x+2.,face.bottom()-1.,face.right()-2.,face.bottom()-1.,1.,base.shade(-0.33));
        if playing {c.fill_rrect(Rect::new(face.x+2.,face.bottom()-4.,face.w-4.,2.),1.,t.brand_sel(brand::COLORED_DARK));}
    }
}

/// Channel name button (rack): `col` = the channel colour. Returns the label colour.
pub fn name_button(c: &mut Canvas, t: &Palette, r: Rect, col: Option<Color>, focused: bool, hover: bool) -> Color {
    let base = t.name_button;
    let face_c = match col {
        Some(col) => col.mix(base, 0.6),
        None => base,
    };
    let hi = t.brand_grey(brand::DARK_HIGHLIGHT);
    let face_c = if hover { face_c.mix(hi, 0.3) } else { face_c };
    let rad = r_btn(t).min(r.h / 2.0);
    if focused {
        outlined(c, r, rad, t.brand_sel(brand::MAIN), face_c.mix(hi, 0.2));
    } else {
        c.fill_rrect(r, rad, face_c);
    }
    if let Some(col) = col {
        // A colour tab at the left edge.
        c.fill_rrect(Rect::new(r.x + 3.0, r.y + 5.0, 3.0, r.h - 10.0), 1.5, col.mix(Color::rgb(0xffffff), 0.25));
    }
    // White on the focused face; dark when a light theme makes the face light.
    if focused { os_theme::fl::readable(Color::rgb(0xffffff), face_c, 0.45) } else { t.name_text }
}

/// A small control box (rack mixer-track and loop boxes, pattern length).
pub fn small_box(c: &mut Canvas, t: &Palette, r: Rect, face_c: Color, hover: bool) {
    outlined(c, r, r_small(t).min(r.h / 2.0), face_c.shade(-0.3), if hover { face_c.mix(t.brand_grey(brand::DARK_HIGHLIGHT), 0.3) } else { face_c });
}

/// A piano-roll / mini-roll note body.
pub fn note(c: &mut Canvas, r: Rect, fill: Color, rim: Color) {
    let rad = 3.0_f32.min(r.w / 2.0).min(r.h / 2.0);
    if r.w < 3.0 || r.h < 3.0 {
        c.fill_rect(r, fill);
        return;
    }
    c.fill_rrect(r, rad, rim);
    c.fill_rrect(r.inset(1.0), (rad - 1.0).max(0.0), fill);
}

/// Track header of the playlist: a rounded tile with an optional colour tab.
pub fn track_header(c: &mut Canvas, t: &Palette, r: Rect, col: Option<Color>, hover: bool) {
    let rad = r_btn(t).min(r.h / 2.0);
    c.fill_rrect(r, rad, if hover { t.track_header.mix(t.brand_grey(brand::DARK_HIGHLIGHT), 0.25) } else { t.track_header });
    if let Some(col) = col {
        c.fill_rrect(Rect::new(r.x + 3.0, r.y + 4.0, 3.0, (r.h - 8.0).max(2.0)), 1.5, col);
    }
}

// ---------------------------------------------------------------- plugin editors

/// Colours of Lemon Studio's own plugin editors in the Lemon design ("Pith": outlined grey panels, dark wells, lemon
/// for what is on). The Lemon palette is fixed, so these are plain colours.
pub mod plug {
    use os_theme::Color;

    /// Editor background.
    pub const BG: Color = Color::rgb(0x2b2b2b);
    /// Panels and cards: outline and fill.
    pub const PANEL_LINE: Color = Color::rgb(0x232323);
    pub const PANEL: Color = Color::rgb(0x333333);
    /// Display wells (graphs, the waveform, fader slots): outline and fill.
    pub const WELL_LINE: Color = Color::rgb(0x181818);
    pub const WELL: Color = Color::rgb(0x1f1f1f);
    /// Fields (lists, button groups): outline and fill.
    pub const FIELD_LINE: Color = Color::rgb(0x1c1c1c);
    pub const FIELD: Color = Color::rgb(0x262626);
    /// Raised button face and its outline.
    pub const FACE: Color = Color::rgb(0x464646);
    pub const FACE_LINE: Color = Color::rgb(0x232323);
    /// Knob track ring.
    pub const TRACK: Color = Color::rgb(0x1d1d1d);
    /// Grid lines in wells, marks and ticks.
    pub const GRID: Color = Color::rgb(0x262626);
    pub const TICK: Color = Color::rgb(0x4a4a4a);
    /// Secondary text (captions, glyphs) and disabled text.
    pub const DIM: Color = Color::rgb(0xa3a3a3);
    pub const FAINT: Color = Color::rgb(0x7f7f7f);
    /// Captions and glyphs of controls that are greyed out (not available yet).
    pub const OFF: Color = Color::rgb(0x5f5f5f);
    /// The large plugin name in wordmarks.
    pub const WORDMARK: Color = Color::rgb(0x929292);
    /// Page strip (standalone editors): background and its bottom line.
    pub const STRIP: Color = Color::rgb(0x252525);
    pub const STRIP_LINE: Color = Color::rgb(0x1c1c1c);
}

/// Plugin knob: a full track ring, the value as an arc in `arc` over 270° (from the centre when `bipolar`), a dark disc
/// and a light pointer. `r` = outer radius, `w` = ring width. Disabled: no arc, a faint pointer.
#[allow(clippy::too_many_arguments)]
pub fn dial(c: &mut Canvas, cx: f32, cy: f32, r: f32, w: f32, value: f32, bipolar: bool, arc: Color, st: State) {
    let v = value.clamp(0.0, 1.0);
    let (start, sweep) = (0.75 * PI, 1.5 * PI);
    let a = start + sweep * v;
    let ring = r - w / 2.0;
    c.arc(cx, cy, ring, start, sweep, w, plug::TRACK);
    let a0 = if bipolar { start + sweep / 2.0 } else { start };
    if !st.disabled && (a - a0).abs() > 0.01 {
        let col = if st.hover || st.pressed { arc.mix(Color::rgb(0xffffff), 0.2) } else { arc };
        c.arc(cx, cy, ring, a0.min(a), (a - a0).abs(), w, col);
    }
    let disc = r - w - 1.5;
    dial_disc(c, cx, cy, disc, st);
    let pc = if st.disabled { plug::FAINT } else { Color::rgb(0xe6e6e6) };
    let (p0, p1) = (disc * 0.25, (disc - 1.5).max(1.0));
    c.line(cx + p0 * a.cos(), cy + p0 * a.sin(), cx + p1 * a.cos(), cy + p1 * a.sin(), (disc * 0.22).clamp(1.4, 2.2), pc);
}

/// The dark disc of a plugin knob (lighter on hover).
pub fn dial_disc(c: &mut Canvas, cx: f32, cy: f32, disc: f32, st: State) {
    let (top, bottom) = if (st.hover || st.pressed) && !st.disabled { (0x5c5c5c, 0x404040) } else { (0x525252, 0x383838) };
    c.fill_rect_gradient(Rect::new(cx - disc, cy - disc, 2.0 * disc, 2.0 * disc), Color::rgb(top), Color::rgb(bottom), disc);
}

/// Toggle in place of a round radio (same centre): a 12 px rounded square, lemon when on. Disabled options are an
/// outline, with a dim inner square when on (they still toggle).
pub fn toggle(c: &mut Canvas, cx: f32, cy: f32, on: bool, st: State) {
    let r = Rect::new(cx - 6.0, cy - 6.0, 12.0, 12.0);
    if st.disabled {
        c.stroke_rrect(r.inset(0.5), 3.5, 1.0, if st.hover { Color::rgb(0x5f5f5f) } else { Color::rgb(0x4f4f4f) });
        if on {
            c.fill_rrect(r.inset(3.0), 2.0, Color::rgb(0x355978));
        }
        return;
    }
    if on {
        c.fill_rrect(r, 4.0, brand::DEEP);
        let (top, bottom) = if st.hover { (Color::rgb(0xffffff).mix(brand::HIGHLIGHT, 0.5), brand::HIGHLIGHT.mix(brand::MAIN, 0.5)) } else { (brand::HIGHLIGHT, brand::MAIN) };
        c.fill_rect_gradient(r.inset(1.0), top, bottom, 3.0);
    } else {
        c.fill_rrect(r, 4.0, if st.hover { Color::rgb(0x111111) } else { plug::FIELD_LINE });
        c.fill_rrect(r.inset(1.0), 3.0, if st.hover { Color::rgb(0x363636) } else { Color::rgb(0x2a2a2a) });
    }
}

/// Panel or card: outlined, radius 10.
pub fn plug_panel(c: &mut Canvas, r: Rect) {
    outlined(c, r, 10.0, plug::PANEL_LINE, plug::PANEL);
}


/// Static, source-drawn hardware identities for stock plugin editors. The
/// Skelly wordmark and all audio/state/parameter identities stay independent.
#[derive(Clone, Copy)]
pub struct HardwareFace {
    pub accent: Color,
    background: Color,
    panel: Color,
    trim: u8,
}

/// The editor's presentation word, never its persisted plugin identifier.
pub fn hardware_identity(word: &str) -> HardwareFace {
    let (accent, background, panel, trim) = match word {
        "BALANCE" => (0xc9d1c5, 0x222b28, 0x38403b, 1),
        "CHORUS" => (0x83c9e8, 0x182831, 0x283d49, 2),
        "FAST DISTORTION" => (0xff925c, 0x30211b, 0x47332a, 3),
        "FILTER" => (0xc7df8a, 0x252b1b, 0x373e28, 4),
        "FLANGER" => (0x65dfd1, 0x182d2d, 0x25413e, 5),
        "FORMULA CONTROLLER" => (0xb1b8ff, 0x242436, 0x373749, 3),
        "PEAK CONTROLLER" => (0xbceba5, 0x202c22, 0x304332, 4),
        "PHASER" => (0xc7a6f5, 0x2d2236, 0x40314e, 2),
        "SOFT CLIPPER" => (0xf0bd7a, 0x30291e, 0x463a2c, 1),
        "STEREO ENHANCER" => (0x8dd5ff, 0x1b2938, 0x263d4d, 4),
        "STEREO SHAPER" => (0x9dd8c0, 0x1e2c2b, 0x30423e, 5),
        "TRANSIENT PROCESSOR" => (0xf5d77e, 0x302b1b, 0x443d28, 3),
        "VOCODER" => (0xb9e792, 0x232d20, 0x34462e, 5),
        "TAPE" => (0xdca780, 0x2e2420, 0x42332b, 1),
        "HALL" => (0x9bbaff, 0x22263a, 0x323a50, 2),
        "DELAY" => (0xe2b376, 0x2e281d, 0x443927, 3),
        "REVERB" => (0x91cbb9, 0x1c302e, 0x2a443d, 5),
        "LIMITER" => (0xf3b2aa, 0x332425, 0x463334, 4),
        "CITRUS" => (0xdcba93, 0x30291f, 0x443a30, 1),
        "TRIO" => (0xbcd2f0, 0x1c2735, 0x2d394c, 2),
        "CHOP" => (0xf2c6a0, 0x302522, 0x49332c, 3),
        "DROP" => (0xb6e7e7, 0x192c30, 0x284148, 5),
        "DRUM SAMPLER" => (0xf5c49f, 0x32281e, 0x483a2d, 3),
        "SAMPLER" => (0xafccae, 0x202b25, 0x2f4035, 1),
        "SLICER" => (0xf1b9d0, 0x30232d, 0x453247, 4),
        "PRESS" => (0xe4c69b, 0x2b2821, 0x413a30, 1),
        "PULP" => (0xd8e6a0, 0x292d20, 0x3b452b, 4),
        "SMITH" => (0xc8b9f0, 0x27243a, 0x39324c, 2),
        "TESLA" => (0xa0d8fb, 0x202b3c, 0x2d4054, 5),
        "COMPRESSOR" => (0xf6bdad, 0x242325, 0x373439, 1),
        "TUNE" => (0xa6f0d4, 0x1b292a, 0x283c3b, 2),
        "BEAT" => (0xb8e1a5, 0x202a2c, 0x344044, 4),
        _ => return HardwareFace { accent: brand::MAIN, background: plug::BG, panel: plug::PANEL, trim: 0 },
    };
    HardwareFace { accent: Color::rgb(accent), background: Color::rgb(background), panel: Color::rgb(panel), trim }
}

/// Paint behind the existing controls. No simulated meters, new hit targets,
/// animation timers, textures, or access to the audio engine.
pub fn hardware_background(c: &mut Canvas, r: Rect, face: HardwareFace) {
    c.clear(face.background);
    if face.trim == 0 || r.w < 20.0 || r.h < 20.0 { return; }
    c.fill_rect_gradient(r, face.background.shade(0.09), face.background.shade(-0.13), 0.0);
    let rail = face.accent.with_alpha(115);
    c.fill_rect(Rect::new(r.x + 6.0, r.y + 1.0, r.w - 12.0, 1.0), rail);
    c.fill_rect(Rect::new(r.x + 6.0, r.bottom() - 2.0, r.w - 12.0, 1.0), rail.with_alpha(52));
}

/// Chassis bevel, finish and peripheral detailing. Detail is confined to the
/// inside edge of existing panels; controls and display wells paint afterwards.
pub fn hardware_panel(c: &mut Canvas, r: Rect, face: HardwareFace) {
    if face.trim == 0 || r.w < 26.0 || r.h < 22.0 {
        plug_panel(c, r);
        return;
    }
    let radius: f32 = match face.trim { 1 => 5.0, 2 => 9.0, 3 => 4.0, 4 => 3.0, _ => 7.0 };
    c.fill_rect_gradient(r, face.panel.shade(0.08), face.panel.shade(-0.12), radius);
    c.stroke_rrect(r.inset(0.5), radius, 1.0, Color::rgb(0x141719));
    let ink = face.accent.with_alpha(105);
    let faint = face.accent.with_alpha(42);
    let (l, t, rr, b) = (r.x, r.y, r.right(), r.bottom());
    c.fill_rect(Rect::new(l + 9.0, t + 2.0, r.w - 18.0, 1.0), faint);
    match face.trim {
        // Machined fasteners in the corner rails.
        1 => for x in [l + 6.0, rr - 6.0] {
            for y in [t + 6.0, b - 6.0] {
                c.fill_circle(x, y, 2.0, Color::rgb(0x161819));
                c.line(x - 1.1, y, x + 1.1, y, 0.8, ink);
            }
        },
        // Twin anodized rails.
        2 => for y in [t + 4.0, b - 4.0] {
            c.fill_rect(Rect::new(l + 10.0, y, (r.w * 0.22).min(r.w - 20.0), 1.0), ink);
            c.fill_rect(Rect::new(rr - 10.0 - (r.w * 0.22).min(r.w - 20.0), y, (r.w * 0.22).min(r.w - 20.0), 1.0), faint);
        },
        // Recessed ventilation slots, strictly along the bottom lip.
        3 => for i in 0..5 {
            let x = r.cx() + (i as f32 - 2.0) * 4.0;
            c.fill_rrect(Rect::new(x - 1.0, b - 4.0, 2.0, 2.0), 0.7, ink);
        },
        // Engraved calibration ticks (static trim, not a signal meter).
        4 => for i in 0..5 {
            let x = l + 6.0 + (r.w - 12.0) * i as f32 / 4.0;
            c.fill_rect(Rect::new(x, b - 4.0, 1.0, 2.0), ink);
        },
        // Patchbay-style corner brackets.
        _ => for (x, sign) in [(l + 4.0, 1.0), (rr - 4.0, -1.0)] {
            c.line(x, t + 5.0, x + sign * 5.0, t + 5.0, 1.0, ink);
            c.line(x, t + 5.0, x, t + 10.0, 1.0, ink);
            c.line(x, b - 5.0, x + sign * 5.0, b - 5.0, 1.0, faint);
            c.line(x, b - 5.0, x, b - 10.0, 1.0, faint);
        },
    }
}

#[cfg(test)]
mod hardware_identity_tests {
    use super::*;
    #[test]
    fn stock_faces_are_distinct_and_have_a_legacy_fallback() {
        let words = ["BALANCE", "CHORUS", "FAST DISTORTION", "FILTER", "FLANGER", "FORMULA CONTROLLER", "PEAK CONTROLLER", "PHASER", "SOFT CLIPPER", "STEREO ENHANCER", "STEREO SHAPER", "TRANSIENT PROCESSOR", "VOCODER", "TAPE", "HALL", "DELAY", "REVERB", "LIMITER", "CITRUS", "TRIO", "CHOP", "DROP", "DRUM SAMPLER", "SAMPLER", "SLICER", "PRESS", "PULP", "SMITH", "TESLA", "COMPRESSOR", "TUNE", "BEAT"];
        for (i, word) in words.iter().enumerate() {
            let face = hardware_identity(word);
            assert!((1..=5).contains(&face.trim), "{word}");
            assert_ne!(face.background, plug::BG, "{word}");
            for other in &words[..i] {
                let previous = hardware_identity(other);
                assert_ne!(face.accent, previous.accent, "{word} / {other}");
                assert_ne!(face.panel, previous.panel, "{word} / {other}");
            }
        }
        let unknown = hardware_identity("UNKNOWN");
        assert_eq!(unknown.trim, 0);
        assert_eq!(unknown.accent, brand::MAIN);
    }

    #[test]
    fn hardware_controls_paint_at_common_dpi_scales() {
        for scale in [1.0f32, 1.25, 1.5, 2.0] {
            let face = hardware_identity("COMPRESSOR");
            let mut c = Canvas::new((180.0*scale).ceil() as u32,(100.0*scale).ceil() as u32,scale).unwrap();
            c.begin_frame(None);
            hardware_background(&mut c,Rect::new(0.,0.,180.,100.),face);
            hardware_panel(&mut c,Rect::new(4.,4.,172.,92.),face);
            let before = c.pixmap.data().to_vec();
            hardware_dial(&mut c,30.,45.,20.,3.,0.7,false,face.accent,State::NORMAL,face);
            hardware_toggle(&mut c,75.,45.,true,State::NORMAL,face);
            hardware_fader_cap(&mut c,120.,45.,face.accent,State::NORMAL);
            assert_ne!(c.pixmap.data(), before.as_slice());
        }
    }
}


/// Material-specific control cap, preserving the existing sweep and hit target.
#[allow(clippy::too_many_arguments)]
pub fn hardware_dial(c: &mut Canvas, cx: f32, cy: f32, r: f32, w: f32, value: f32, bipolar: bool, arc: Color, st: State, face: HardwareFace) {
    let v = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    let d = r - w - 1.5;
    if face.trim == 0 || r < 13.0 || d <= 4.0 {
        dial(c, cx, cy, r, w, v, bipolar, arc, st);
        return;
    }
    let (start, sweep) = (0.75 * PI, 1.5 * PI);
    let a = start + sweep * v;
    let origin = if bipolar { start + sweep * 0.5 } else { start };
    let ring = r - w * 0.5;
    c.arc(cx, cy, ring, start, sweep, w, plug::TRACK);
    if !st.disabled && (a-origin).abs() > 0.01 {
        let color = if st.hover || st.pressed { arc.mix(Color::rgb(0xffffff), 0.2) } else { arc };
        c.arc(cx, cy, ring, origin.min(a), (a-origin).abs(), w, color);
    }
    let cap = match face.trim {
        1 => Color::rgb(0x676761),
        2 => Color::rgb(0x48505a),
        3 => Color::rgb(0x44403e),
        4 => Color::rgb(0x62635a),
        _ => Color::rgb(0x39454b),
    }.mix(face.panel, 0.22);
    let lit = (st.hover || st.pressed) && !st.disabled;
    c.fill_circle(cx,cy,d,Color::rgb(0x141719));
    let inner = d-0.9;
    c.fill_rect_gradient(Rect::new(cx-inner,cy-inner,2.0*inner,2.0*inner),cap.shade(if lit {0.22} else {0.12}),cap.shade(-0.28),inner);
    if d >= 8.0 {
        let detail = Color::rgb(0xe1e4e5).with_alpha(if st.disabled {24} else {67});
        match face.trim {
            1 | 2 => c.stroke_circle(cx,cy,d-2.0,0.8,detail),
            3 => for i in 0..12 {
                let t = i as f32 * PI / 6.0;
                c.line(cx+(d-3.0)*t.cos(),cy+(d-3.0)*t.sin(),cx+(d-1.2)*t.cos(),cy+(d-1.2)*t.sin(),0.8,detail);
            },
            4 => for i in 0..7 {
                let t = start+sweep*i as f32/6.0;
                c.line(cx+(d-3.0)*t.cos(),cy+(d-3.0)*t.sin(),cx+(d-1.3)*t.cos(),cy+(d-1.3)*t.sin(),0.7,detail);
            },
            _ => c.stroke_circle(cx,cy,d*0.56,0.8,detail),
        }
    }
    let pointer = if st.disabled { plug::FAINT } else { Color::rgb(0xf0efeb) };
    let (p0,p1) = (d*0.25,(d-1.5).max(1.0));
    c.line(cx+p0*a.cos(),cy+p0*a.sin(),cx+p1*a.cos(),cy+p1*a.sin(),(d*0.22).clamp(1.4,2.2),pointer);
}

/// Recessed mechanical selector: same footprint and state as the legacy toggle.
pub fn hardware_toggle(c: &mut Canvas, cx: f32, cy: f32, on: bool, st: State, face: HardwareFace) {
    if face.trim == 0 || st.disabled { toggle(c,cx,cy,on,st); return; }
    let r = Rect::new(cx-6.0,cy-6.0,12.0,12.0);
    let cap = if st.pressed { Color::rgb(0x303638) } else if st.hover { Color::rgb(0x656b6a) } else { Color::rgb(0x4c5252) };
    c.fill_rect_gradient(r,cap.shade(0.12),cap.shade(-0.24),3.0);
    c.stroke_rrect(r.inset(0.5),3.0,1.0,Color::rgb(0x16191a));
    c.fill_rrect(Rect::new(cx-3.0,cy-2.0,6.0,4.0),1.0,if on {face.accent} else {Color::rgb(0x242829)});
}

/// Metal fader cap: the caller's color retains its signal/channel meaning.
pub fn hardware_fader_cap(c: &mut Canvas, x: f32, y: f32, color: Color, st: State) {
    let r = Rect::new(x-9.0,y-5.0,18.0,10.0);
    let cap = if st.disabled {Color::rgb(0x383b3b)} else if st.hover || st.pressed {Color::rgb(0x777d7e)} else {Color::rgb(0x5d6365)};
    c.fill_rect_gradient(r,cap.shade(0.16),cap.shade(-0.25),2.0);
    c.stroke_rrect(r.inset(0.5),2.0,1.0,Color::rgb(0x17191a));
    c.fill_rect(Rect::new(x-6.0,y-0.5,12.0,1.0),if st.disabled {plug::FAINT} else {color});
}

/// Greys out a panel (`plug_panel`) whose controls do nothing yet: the editor background over it, at the strength of
/// the app's veil over controls that are not available.
pub fn plug_veil(c: &mut Canvas, r: Rect) {
    c.fill_rrect(r, 10.0, plug::BG.with_alpha(155));
}

/// Display well (graphs, waveform), radius `radius`.
pub fn plug_well(c: &mut Canvas, r: Rect, radius: f32) {
    outlined(c, r, radius, plug::WELL_LINE, plug::WELL);
}

/// Field (list box, button group): outlined dark rounded box; hover lifts it, pressed darkens it.
pub fn field(c: &mut Canvas, r: Rect, st: State) {
    let fill = if st.pressed { Color::rgb(0x1f1f1f) } else if st.hover { Color::rgb(0x2f2f2f) } else { plug::FIELD };
    outlined(c, r, 6.0_f32.min(r.h / 2.0), plug::FIELD_LINE, fill);
}

/// Raised button (rounded square, radius `radius`): grey face with a dark outline, lit lemon when `st.on`; disabled,
/// only an outline (olive when on, as a disabled `toggle`). Returns the colour for its label or glyph.
pub fn plug_button(c: &mut Canvas, r: Rect, radius: f32, st: State) -> Color {
    if st.disabled {
        c.stroke_rrect(r.inset(0.5), (radius - 0.5).max(0.0), 1.0, if st.on { Color::rgb(0x355978) } else { plug::FACE });
        return plug::OFF;
    }
    if st.on {
        c.fill_rrect(r, radius, brand::DEEP);
        lit(c, r.inset(1.0), (radius - 1.0).max(0.0), st.hover);
        return brand::COLORED_DARK;
    }
    let fill = if st.pressed { Color::rgb(0x3a3a3a) } else if st.hover { Color::rgb(0x525252) } else { plug::FACE };
    outlined(c, r, radius, plug::FACE_LINE, fill);
    if st.hover { Color::rgb(0xffffff) } else { brand::TEXT }
}

/// Text drawn letter by letter with `track` px between letters, left edge at `x`, top at `y`; returns its width.
pub fn spaced(c: &mut Canvas, f: Font, x: f32, y: f32, col: Color, s: &str, track: f32) -> f32 {
    let mut cx = x;
    for (i, ch) in s.chars().enumerate() {
        if i > 0 {
            cx += track;
        }
        let mut b = [0; 4];
        let g = ch.encode_utf8(&mut b);
        c.text(f, cx.round(), y, col, g);
        cx += c.text_width(f, g);
    }
    cx - x
}

/// Width of [`spaced`] text.
pub fn spaced_width(c: &mut Canvas, f: Font, s: &str, track: f32) -> f32 {
    let n = s.chars().count();
    s.chars().map(|ch| c.text_width(f, ch.encode_utf8(&mut [0; 4]))).sum::<f32>() + track * n.saturating_sub(1) as f32
}

/// A compact native Skell skull used by plug-in wordmarks. `s` is half the head width.
pub fn skell_mark(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Color) {
    let hole = plug::BG;
    // Soft green halo, followed by a solid skull silhouette.
    c.fill_circle(cx, cy, s * 1.45, col.with_alpha(20));
    let head = Rect::new(cx - s, cy - s, s * 2.0, s * 1.48);
    c.fill_rrect(head, s * 0.56, col);
    let jaw = Rect::new(cx - s * 0.68, cy + s * 0.24, s * 1.36, s * 0.72);
    c.fill_rrect(jaw, s * 0.16, col);
    // Eye sockets, nose and teeth are cut out in matte black.
    c.fill_circle(cx - s * 0.38, cy - s * 0.03, s * 0.22, hole);
    c.fill_circle(cx + s * 0.38, cy - s * 0.03, s * 0.22, hole);
    c.fill_polygon(&[
        (cx, cy + s * 0.18),
        (cx - s * 0.15, cy + s * 0.43),
        (cx + s * 0.15, cy + s * 0.43),
    ], hole);
    c.line(cx - s * 0.38, cy + s * 0.62, cx + s * 0.38, cy + s * 0.62, 0.85, hole);
    c.line(cx - s * 0.13, cy + s * 0.66, cx - s * 0.13, cy + s * 0.89, 0.8, hole);
    c.line(cx + s * 0.13, cy + s * 0.66, cx + s * 0.13, cy + s * 0.89, 0.8, hole);
}

/// Kept as a source-compatible alias for internal callers with the older helper name.
pub fn lemon_mark(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Color) {
    skell_mark(c, cx, cy, s, col);
}

/// A Skell wordmark: a native skull and "SKELLY" in neon green above `name`, right-aligned at
/// `right` (or left-aligned at `right` when `left`). `top` = top of the small line.
pub fn wordmark(c: &mut Canvas, x: f32, top: f32, left: bool, name: &str, big: Font, small: Font) {
    let (wn, ws) = (spaced_width(c, big, name, 3.0), spaced_width(c, small, "SKELLY", 2.0));
    let lh_s = c.line_height(small);
    let x0 = if left { x } else { x - wn };
    let sx = if left { x0 + 17.0 } else { (x - ws).max(x0 + 17.0) };
    skell_mark(c, sx - 10.0, top + lh_s / 2.0, 5.2, brand::MAIN);
    spaced(c, small, sx, top, brand::MAIN, "SKELLY", 2.0);
    spaced(c, big, x0, top + lh_s - 2.0, plug::WORDMARK, name, 3.0);
}

/// A text tab of a set (envelope targets), `x` = the text's left edge: the chosen one is a dark rounded pill with its
/// name in `col`.
#[allow(clippy::too_many_arguments)]
pub fn text_tab(c: &mut Canvas, cell: Rect, x: f32, name: &str, font: Font, col: Color, active: bool, st: State) {
    let pill = Rect::new(cell.x, cell.y + 4.0, cell.w, cell.h - 8.0);
    if active {
        outlined(c, pill, 7.0, plug::FIELD_LINE, plug::FIELD);
    } else if st.hover {
        c.fill_rrect(pill, 7.0, Color::rgb(0x333333));
    }
    let ink = if active { col } else if st.hover { brand::TEXT } else { plug::DIM };
    let lh = c.line_height(font);
    c.text(font, x, (cell.cy() - lh / 2.0).round(), ink, name);
}

/// A small button of a set (LFO shapes): the chosen one on a dark rounded square. Returns its glyph colour (`col`
/// when chosen, `plug::OFF` when disabled).
pub fn choice_button(c: &mut Canvas, r: Rect, on: bool, col: Color, st: State) -> Color {
    if st.disabled {
        if on {
            outlined(c, r, 5.0, plug::FIELD_LINE, plug::FIELD);
        }
        return plug::OFF;
    }
    if on {
        outlined(c, r, 5.0, plug::FIELD_LINE, plug::FIELD);
    } else if st.hover {
        c.fill_rrect(r, 5.0, Color::rgb(0x3d3d3d));
    }
    if on { col } else if st.hover { brand::TEXT } else { plug::DIM }
}

/// The page strip of a standalone plugin editor (`r` = the strip row): the chosen page's cell lit lemon. `icon`
/// paints page `i`'s icon centred at (x, y) in the given colour.
#[allow(clippy::too_many_arguments)]
pub fn page_strip(c: &mut Canvas, r: Rect, pages: u8, active: u8, hover: Option<u8>, cell_x: &dyn Fn(u8) -> f32, icon: &mut dyn FnMut(&mut Canvas, u8, f32, f32, Color)) {
    c.fill_rect(r, plug::STRIP);
    c.fill_rect(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), plug::STRIP_LINE);
    for i in 0..pages {
        let x = cell_x(i);
        let cell = Rect::new(x + 4.0, r.y + 5.0, 37.0, r.h - 11.0);
        let on = i == active;
        if on {
            lit(c, cell, 8.0, false);
        } else if hover == Some(i) {
            c.fill_rrect(cell, 8.0, Color::rgb(0x333333));
        }
        let col = if on { brand::COLORED_DARK } else if hover == Some(i) { brand::TEXT } else { plug::DIM };
        icon(c, i, cell.cx(), cell.cy(), col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use os_theme::Design;

    #[test]
    fn lemon_widgets_paint() {
        let mut c = Canvas::new(220, 140, 1.5).unwrap();
        let t = os_theme::design::palette(Design::Lemon, None);
        assert!(on(&t));
        for st in [State::NORMAL, State::hover(true), State::new(false, true, false), State::new(false, false, true), State::NORMAL.with_disabled(true)] {
            super::super::button(&mut c, &t, Rect::new(2.0, 2.0, 30.0, 33.0), st);
            super::super::led(&mut c, &t, 50.0, 20.0, 6.0, st);
            for look in [KnobLook::Ring, KnobLook::Ball, KnobLook::Row, KnobLook::Mixer { halo: 15.0, arc: true }] {
                super::super::knob(&mut c, &t, 80.0, 30.0, 10.0, 0.3, true, look, st);
            }
            super::super::combo(&mut c, &t, Rect::new(2.0, 60.0, 100.0, 23.0), "All", Font::new(15), st);
            super::super::scrollbar(&mut c, &t, Rect::new(110.0, 2.0, 10.0, 100.0), true, 5.0, 10.0, 40.0, st);
            super::super::fader_handle(&mut c, &t, 150.0, 50.0, st.on, st);
            step(&mut c, &t, Rect::new(160.0, 90.0, 13.0, 19.0), st.on, true, false, st.hover, st.on);
            name_button(&mut c, &t, Rect::new(10.0, 100.0, 80.0, 26.0), Some(Color::rgb(0x8040c0)), st.on, st.hover);
        }
        popup(&mut c, &t, Rect::new(120.0, 80.0, 90.0, 50.0));
    }
}
