//! Windowing, canvas drawing, and widgets for Gold — thin wrappers over the
//! Melt GUI intrinsics (`__gold_gui_*`, `__gold_window_*`).
//!
//! On Windows these map to real Win32 windows; elsewhere the window
//! functions are stubs and dialogs fall back to the terminal.

#![allow(non_snake_case, dead_code)]

use std::os::raw::c_char;

extern "C" {
    fn __gold_window_show(title: *const c_char, message: *const c_char, flags: i64);
    fn __gold_window_ask_yes_no(title: *const c_char, message: *const c_char) -> i64;
    fn __gold_gui_open_dialog(title: *const c_char, initial: *const c_char) -> *mut c_char;
    fn __gold_gui_save_dialog(title: *const c_char, initial: *const c_char) -> *mut c_char;
    fn __gold_gui_open(title: *const c_char, width: i64, height: i64) -> i64;
    fn __gold_gui_close(window: i64);
    fn __gold_gui_is_open(window: i64) -> i64;
    fn __gold_gui_set_title(window: i64, title: *const c_char);
    fn __gold_gui_set_window_title(window: i64, title: *const c_char) -> i64;
    fn __gold_gui_set_clipboard_text(text: *const c_char) -> i64;
    fn __gold_gui_get_clipboard_text() -> *mut c_char;
    fn __gold_gui_poll(window: i64, events: *mut u8) -> i64;
    fn __gold_gui_key_state(window: i64, virtual_key: i64) -> i64;
    fn __gold_gui_modifiers(window: i64) -> i64;
    fn __gold_gui_clear(window: i64, color: i64);
    fn __gold_gui_fill_rect(window: i64, x: i64, y: i64, width: i64, height: i64, color: i64);
    fn __gold_gui_draw_rect(window: i64, x: i64, y: i64, width: i64, height: i64, color: i64, thickness: i64);
    fn __gold_gui_draw_line(window: i64, x0: i64, y0: i64, x1: i64, y1: i64, color: i64, thickness: i64);
    fn __gold_gui_draw_circle(window: i64, cx: i64, cy: i64, radius: i64, color: i64, filled: i64);
    fn __gold_gui_draw_text(window: i64, x: i64, y: i64, text: *const c_char, color: i64, size: i64);
    fn __gold_gui_present(window: i64);
    fn __gold_sleep_ms(milliseconds: i64);
    fn __gold_gui_label(window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64;
    fn __gold_gui_button(window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64;
    fn __gold_gui_entry(window: i64, x: i64, y: i64, width: i64, height: i64) -> i64;
    fn __gold_gui_widget_move(widget: i64, x: i64, y: i64, width: i64, height: i64);
    fn __gold_gui_widget_get_text(widget: i64) -> *mut c_char;
    fn __gold_gui_widget_set_text(widget: i64, text: *const c_char);
    fn __gold_gui_widget_set_enabled(widget: i64, enabled: i64);
    fn __gold_gui_widget_set_focus(widget: i64);
    fn __gold_gui_frame(window: i64, x: i64, y: i64, width: i64, height: i64) -> i64;
    fn __gold_gui_widget_rect(widget: i64, out: *mut i64);
    fn __gold_gui_client_size(window: i64, out: *mut i64);
}

#[inline]
unsafe fn event_at(events: *const u8, index: usize) -> i64 {
    let data = *(events.add(8) as *const *const i64);
    *data.add(index)
}

// Dialogs -------------------------------------------------------------------
fn show_message_impl(title: *const c_char, message: *const c_char) {
    unsafe { __gold_window_show(title, message, 0) }
}
fn show_info_impl(title: *const c_char, message: *const c_char) {
    unsafe { __gold_window_show(title, message, 64) }
}
fn show_warning_impl(title: *const c_char, message: *const c_char) {
    unsafe { __gold_window_show(title, message, 48) }
}
fn show_error_impl(title: *const c_char, message: *const c_char) {
    unsafe { __gold_window_show(title, message, 16) }
}
fn ask_yes_no_impl(title: *const c_char, message: *const c_char) -> i64 {
    unsafe { __gold_window_ask_yes_no(title, message) }
}
fn open_file_dialog_impl(title: *const c_char, initial: *const c_char) -> *mut c_char {
    unsafe { __gold_gui_open_dialog(title, initial) }
}
fn save_file_dialog_impl(title: *const c_char, initial: *const c_char) -> *mut c_char {
    unsafe { __gold_gui_save_dialog(title, initial) }
}
fn set_window_title_impl(window: i64, title: *const c_char) -> i64 {
    unsafe { __gold_gui_set_window_title(window, title) }
}
fn set_clipboard_text_impl(text: *const c_char) -> i64 {
    unsafe { __gold_gui_set_clipboard_text(text) }
}
fn get_clipboard_text_impl() -> *mut c_char {
    unsafe { __gold_gui_get_clipboard_text() }
}

// Window lifecycle -----------------------------------------------------------
fn open_window_impl(title: *const c_char, width: i64, height: i64) -> i64 {
    unsafe { __gold_gui_open(title, width, height) }
}
fn close_window_impl(window: i64) {
    unsafe { __gold_gui_close(window) }
}
fn window_is_open_impl(window: i64) -> i64 {
    unsafe { __gold_gui_is_open(window) }
}
fn set_title_impl(window: i64, title: *const c_char) {
    unsafe { __gold_gui_set_title(window, title) }
}

// Events ---------------------------------------------------------------------
fn poll_impl(window: i64, events: *mut u8) -> i64 {
    unsafe { __gold_gui_poll(window, events) }
}
fn event_field_impl(events: *mut u8, index: usize) -> i64 {
    unsafe { event_at(events, index) }
}
fn key_down_impl(window: i64, virtual_key: i64) -> i64 {
    unsafe { __gold_gui_key_state(window, virtual_key) }
}
fn modifiers_impl(window: i64) -> i64 {
    unsafe { __gold_gui_modifiers(window) }
}

// Canvas ---------------------------------------------------------------------
fn rgb_impl(red: i64, green: i64, blue: i64) -> i64 {
    red * 65536 + green * 256 + blue
}
fn clear_impl(window: i64, color: i64) {
    unsafe { __gold_gui_clear(window, color) }
}
fn fill_rect_impl(window: i64, x: i64, y: i64, width: i64, height: i64, color: i64) {
    unsafe { __gold_gui_fill_rect(window, x, y, width, height, color) }
}
fn draw_rect_impl(window: i64, x: i64, y: i64, width: i64, height: i64, color: i64, thickness: i64) {
    unsafe { __gold_gui_draw_rect(window, x, y, width, height, color, thickness) }
}
fn draw_line_impl(window: i64, x0: i64, y0: i64, x1: i64, y1: i64, color: i64, thickness: i64) {
    unsafe { __gold_gui_draw_line(window, x0, y0, x1, y1, color, thickness) }
}
fn draw_circle_impl(window: i64, cx: i64, cy: i64, radius: i64, color: i64, filled: i64) {
    unsafe { __gold_gui_draw_circle(window, cx, cy, radius, color, filled) }
}
fn draw_text_impl(window: i64, x: i64, y: i64, text: *const c_char, color: i64, size: i64) {
    unsafe { __gold_gui_draw_text(window, x, y, text, color, size) }
}
fn present_impl(window: i64) {
    unsafe { __gold_gui_present(window) }
}
fn sleep_ms_impl(milliseconds: i64) {
    unsafe { __gold_sleep_ms(milliseconds) }
}

// Widgets --------------------------------------------------------------------
fn label_impl(window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64 {
    unsafe { __gold_gui_label(window, text, x, y, width, height) }
}
fn button_impl(window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64 {
    unsafe { __gold_gui_button(window, text, x, y, width, height) }
}
fn entry_impl(window: i64, x: i64, y: i64, width: i64, height: i64) -> i64 {
    unsafe { __gold_gui_entry(window, x, y, width, height) }
}
fn widget_move_impl(widget: i64, x: i64, y: i64, width: i64, height: i64) {
    unsafe { __gold_gui_widget_move(widget, x, y, width, height) }
}
fn widget_text_impl(widget: i64) -> *mut c_char {
    unsafe { __gold_gui_widget_get_text(widget) }
}
fn widget_set_text_impl(widget: i64, text: *const c_char) {
    unsafe { __gold_gui_widget_set_text(widget, text) }
}
fn widget_set_enabled_impl(widget: i64, enabled: i64) {
    unsafe { __gold_gui_widget_set_enabled(widget, enabled) }
}
fn widget_focus_impl(widget: i64) {
    unsafe { __gold_gui_widget_set_focus(widget) }
}
fn frame_impl(window: i64, x: i64, y: i64, width: i64, height: i64) -> i64 {
    unsafe { __gold_gui_frame(window, x, y, width, height) }
}

// Geometry and layout ---------------------------------------------------------
// Rectangles are [x, y, width, height] in the parent window's client area.
// The place_* helpers stack widgets relative to other widgets so layout
// code reads top-to-bottom instead of tracking absolute coordinates:

fn rect_of(widget: i64) -> [i64; 4] {
    let mut out = [0i64; 4];
    unsafe { __gold_gui_widget_rect(widget, out.as_mut_ptr()) };
    out
}

fn widget_x_impl(widget: i64) -> i64 {
    rect_of(widget)[0]
}
fn widget_y_impl(widget: i64) -> i64 {
    rect_of(widget)[1]
}
fn widget_width_impl(widget: i64) -> i64 {
    rect_of(widget)[2]
}
fn widget_height_impl(widget: i64) -> i64 {
    rect_of(widget)[3]
}

fn client_size_of(window: i64) -> [i64; 2] {
    let mut out = [0i64; 2];
    unsafe { __gold_gui_client_size(window, out.as_mut_ptr()) };
    out
}

fn window_width_impl(window: i64) -> i64 {
    client_size_of(window)[0]
}
fn window_height_impl(window: i64) -> i64 {
    client_size_of(window)[1]
}

/// Move `widget` to just below `anchor`, keeping its size, with `gap`
/// pixels between them.
fn place_below_impl(widget: i64, anchor: i64, gap: i64) {
    let anchor_rect = rect_of(anchor);
    let rect = rect_of(widget);
    unsafe {
        __gold_gui_widget_move(
            widget,
            anchor_rect[0],
            anchor_rect[1] + anchor_rect[3] + gap,
            rect[2],
            rect[3],
        )
    };
}

/// Move `widget` to just right of `anchor`, keeping its size, with `gap`
/// pixels between them.
fn place_right_impl(widget: i64, anchor: i64, gap: i64) {
    let anchor_rect = rect_of(anchor);
    let rect = rect_of(widget);
    unsafe {
        __gold_gui_widget_move(
            widget,
            anchor_rect[0] + anchor_rect[2] + gap,
            anchor_rect[1],
            rect[2],
            rect[3],
        )
    };
}

/// Center `widget` in `window`, keeping its size. No-op when the window
/// size is unknown (non-Windows stub platforms).
fn center_in_window_impl(widget: i64, window: i64) {
    let size = client_size_of(window);
    let rect = rect_of(widget);
    if size[0] > 0 && size[1] > 0 {
        unsafe {
            __gold_gui_widget_move(
                widget,
                (size[0] - rect[2]) / 2,
                (size[1] - rect[3]) / 2,
                rect[2],
                rect[3],
            )
        };
    }
}

// Constant helpers ------------------------------------------------------------
fn event_const_impl(value: i64) -> i64 {
    value
}

// Event field accessors --------------------------------------------------------
fn event_x_impl(events: *mut u8) -> i64 {
    event_field_impl(events, 0)
}
fn event_y_impl(events: *mut u8) -> i64 {
    event_field_impl(events, 1)
}
fn event_key_impl(events: *mut u8) -> i64 {
    event_field_impl(events, 2)
}
fn event_button_impl(events: *mut u8) -> i64 {
    event_field_impl(events, 3)
}
fn event_mods_impl(events: *mut u8) -> i64 {
    event_field_impl(events, 4)
}
fn event_widget_impl(events: *mut u8) -> i64 {
    event_field_impl(events, 5)
}

// Constant helpers ------------------------------------------------------------
fn event_none_impl() -> i64 {
    0
}
fn event_quit_impl() -> i64 {
    1
}
fn event_key_down_impl() -> i64 {
    2
}
fn event_key_up_impl() -> i64 {
    3
}
fn event_mouse_down_impl() -> i64 {
    4
}
fn event_mouse_up_impl() -> i64 {
    5
}
fn event_mouse_move_impl() -> i64 {
    6
}
fn event_resize_impl() -> i64 {
    7
}
fn event_command_impl() -> i64 {
    8
}
fn event_char_impl() -> i64 {
    9
}
fn event_wheel_impl() -> i64 {
    10
}
fn vk_left_impl() -> i64 {
    37
}
fn vk_up_impl() -> i64 {
    38
}
fn vk_right_impl() -> i64 {
    39
}
fn vk_down_impl() -> i64 {
    40
}
fn vk_space_impl() -> i64 {
    32
}
fn vk_enter_impl() -> i64 {
    13
}
fn vk_escape_impl() -> i64 {
    27
}
fn vk_backspace_impl() -> i64 {
    8
}
fn key_w_impl() -> i64 {
    87
}
fn key_a_impl() -> i64 {
    65
}
fn key_s_impl() -> i64 {
    83
}
fn key_d_impl() -> i64 {
    68
}
fn key_r_impl() -> i64 {
    82
}

macro_rules! export {
    ($($name:ident = $target:ident ($($p:ident: $t:ty),*) -> $r:ty;)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name($($p: $t),*) -> $r {
            $target($($p),*)
        }
    )*};
}

export! {
    // Dialogs
    window__show_message = show_message_impl (title: *const c_char, message: *const c_char) -> ();
    window__show_info = show_info_impl (title: *const c_char, message: *const c_char) -> ();
    window__show_warning = show_warning_impl (title: *const c_char, message: *const c_char) -> ();
    window__show_error = show_error_impl (title: *const c_char, message: *const c_char) -> ();
    window__ask_yes_no = ask_yes_no_impl (title: *const c_char, message: *const c_char) -> i64;
    window__open_file_dialog = open_file_dialog_impl (title: *const c_char, initial: *const c_char) -> *mut c_char;
    window__save_file_dialog = save_file_dialog_impl (title: *const c_char, initial: *const c_char) -> *mut c_char;
    // Window lifecycle
    window__open_window = open_window_impl (title: *const c_char, width: i64, height: i64) -> i64;
    window__close_window = close_window_impl (window: i64) -> ();
    window__window_is_open = window_is_open_impl (window: i64) -> i64;
    window__set_title = set_title_impl (window: i64, title: *const c_char) -> ();
    // Event kinds
    window__event_none = event_none_impl () -> i64;
    window__event_quit = event_quit_impl () -> i64;
    window__event_key_down = event_key_down_impl () -> i64;
    window__event_key_up = event_key_up_impl () -> i64;
    window__event_mouse_down = event_mouse_down_impl () -> i64;
    window__event_mouse_up = event_mouse_up_impl () -> i64;
    window__event_mouse_move = event_mouse_move_impl () -> i64;
    window__event_resize = event_resize_impl () -> i64;
    window__event_command = event_command_impl () -> i64;
    window__event_char = event_char_impl () -> i64;
    window__event_wheel = event_wheel_impl () -> i64;
    // Events
    window__poll = poll_impl (window: i64, events: *mut u8) -> i64;
    window__event_x = event_x_impl (events: *mut u8) -> i64;
    window__event_y = event_y_impl (events: *mut u8) -> i64;
    window__event_key = event_key_impl (events: *mut u8) -> i64;
    window__event_button = event_button_impl (events: *mut u8) -> i64;
    window__event_mods = event_mods_impl (events: *mut u8) -> i64;
    window__event_widget = event_widget_impl (events: *mut u8) -> i64;
    window__key_down = key_down_impl (window: i64, virtual_key: i64) -> i64;
    window__modifiers = modifiers_impl (window: i64) -> i64;
    // Virtual keys
    window__vk_left = vk_left_impl () -> i64;
    window__vk_up = vk_up_impl () -> i64;
    window__vk_right = vk_right_impl () -> i64;
    window__vk_down = vk_down_impl () -> i64;
    window__vk_space = vk_space_impl () -> i64;
    window__vk_enter = vk_enter_impl () -> i64;
    window__vk_escape = vk_escape_impl () -> i64;
    window__vk_backspace = vk_backspace_impl () -> i64;
    window__key_w = key_w_impl () -> i64;
    window__key_a = key_a_impl () -> i64;
    window__key_s = key_s_impl () -> i64;
    window__key_d = key_d_impl () -> i64;
    window__key_r = key_r_impl () -> i64;
    // Canvas
    window__rgb = rgb_impl (red: i64, green: i64, blue: i64) -> i64;
    window__clear = clear_impl (window: i64, color: i64) -> ();
    window__fill_rect = fill_rect_impl (window: i64, x: i64, y: i64, width: i64, height: i64, color: i64) -> ();
    window__draw_rect = draw_rect_impl (window: i64, x: i64, y: i64, width: i64, height: i64, color: i64, thickness: i64) -> ();
    window__draw_line = draw_line_impl (window: i64, x0: i64, y0: i64, x1: i64, y1: i64, color: i64, thickness: i64) -> ();
    window__draw_circle = draw_circle_impl (window: i64, cx: i64, cy: i64, radius: i64, color: i64, filled: i64) -> ();
    window__draw_text = draw_text_impl (window: i64, x: i64, y: i64, text: *const c_char, color: i64, size: i64) -> ();
    window__present = present_impl (window: i64) -> ();
    window__sleep_ms = sleep_ms_impl (milliseconds: i64) -> ();
    // Widgets
    window__label = label_impl (window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64;
    window__button = button_impl (window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64;
    window__entry = entry_impl (window: i64, x: i64, y: i64, width: i64, height: i64) -> i64;
    window__widget_move = widget_move_impl (widget: i64, x: i64, y: i64, width: i64, height: i64) -> ();
    window__widget_text = widget_text_impl (widget: i64) -> *mut c_char;
    window__widget_set_text = widget_set_text_impl (widget: i64, text: *const c_char) -> ();
    window__widget_set_enabled = widget_set_enabled_impl (widget: i64, enabled: i64) -> ();
    window__widget_focus = widget_focus_impl (widget: i64) -> ();
    window__frame = frame_impl (window: i64, x: i64, y: i64, width: i64, height: i64) -> i64;
    window__widget_x = widget_x_impl (widget: i64) -> i64;
    window__widget_y = widget_y_impl (widget: i64) -> i64;
    window__widget_width = widget_width_impl (widget: i64) -> i64;
    window__widget_height = widget_height_impl (widget: i64) -> i64;
    window__window_width = window_width_impl (window: i64) -> i64;
    window__window_height = window_height_impl (window: i64) -> i64;
    window__place_below = place_below_impl (widget: i64, anchor: i64, gap: i64) -> ();
    window__place_right = place_right_impl (widget: i64, anchor: i64, gap: i64) -> ();
    window__center_in_window = center_in_window_impl (widget: i64, window: i64) -> ();
    // gwindow aliases
    gwindow__show_message = show_message_impl (title: *const c_char, message: *const c_char) -> ();
    gwindow__show_info = show_info_impl (title: *const c_char, message: *const c_char) -> ();
    gwindow__show_warning = show_warning_impl (title: *const c_char, message: *const c_char) -> ();
    gwindow__show_error = show_error_impl (title: *const c_char, message: *const c_char) -> ();
    gwindow__ask_yes_no = ask_yes_no_impl (title: *const c_char, message: *const c_char) -> i64;
    gwindow__open_file_dialog = open_file_dialog_impl (title: *const c_char, initial: *const c_char) -> *mut c_char;
    gwindow__save_file_dialog = save_file_dialog_impl (title: *const c_char, initial: *const c_char) -> *mut c_char;
    gwindow__open_window = open_window_impl (title: *const c_char, width: i64, height: i64) -> i64;
    gwindow__close_window = close_window_impl (window: i64) -> ();
    gwindow__window_is_open = window_is_open_impl (window: i64) -> i64;
    gwindow__set_title = set_title_impl (window: i64, title: *const c_char) -> ();
    gwindow__event_none = event_none_impl () -> i64;
    gwindow__event_quit = event_quit_impl () -> i64;
    gwindow__event_key_down = event_key_down_impl () -> i64;
    gwindow__event_key_up = event_key_up_impl () -> i64;
    gwindow__event_mouse_down = event_mouse_down_impl () -> i64;
    gwindow__event_mouse_up = event_mouse_up_impl () -> i64;
    gwindow__event_mouse_move = event_mouse_move_impl () -> i64;
    gwindow__event_resize = event_resize_impl () -> i64;
    gwindow__event_command = event_command_impl () -> i64;
    gwindow__event_char = event_char_impl () -> i64;
    gwindow__event_wheel = event_wheel_impl () -> i64;
    gwindow__poll = poll_impl (window: i64, events: *mut u8) -> i64;
    gwindow__event_x = event_x_impl (events: *mut u8) -> i64;
    gwindow__event_y = event_y_impl (events: *mut u8) -> i64;
    gwindow__event_key = event_key_impl (events: *mut u8) -> i64;
    gwindow__event_button = event_button_impl (events: *mut u8) -> i64;
    gwindow__event_mods = event_mods_impl (events: *mut u8) -> i64;
    gwindow__event_widget = event_widget_impl (events: *mut u8) -> i64;
    gwindow__key_down = key_down_impl (window: i64, virtual_key: i64) -> i64;
    gwindow__modifiers = modifiers_impl (window: i64) -> i64;
    gwindow__vk_left = vk_left_impl () -> i64;
    gwindow__vk_up = vk_up_impl () -> i64;
    gwindow__vk_right = vk_right_impl () -> i64;
    gwindow__vk_down = vk_down_impl () -> i64;
    gwindow__vk_space = vk_space_impl () -> i64;
    gwindow__vk_enter = vk_enter_impl () -> i64;
    gwindow__vk_escape = vk_escape_impl () -> i64;
    gwindow__vk_backspace = vk_backspace_impl () -> i64;
    gwindow__key_w = key_w_impl () -> i64;
    gwindow__key_a = key_a_impl () -> i64;
    gwindow__key_s = key_s_impl () -> i64;
    gwindow__key_d = key_d_impl () -> i64;
    gwindow__key_r = key_r_impl () -> i64;
    gwindow__rgb = rgb_impl (red: i64, green: i64, blue: i64) -> i64;
    gwindow__clear = clear_impl (window: i64, color: i64) -> ();
    gwindow__fill_rect = fill_rect_impl (window: i64, x: i64, y: i64, width: i64, height: i64, color: i64) -> ();
    gwindow__draw_rect = draw_rect_impl (window: i64, x: i64, y: i64, width: i64, height: i64, color: i64, thickness: i64) -> ();
    gwindow__draw_line = draw_line_impl (window: i64, x0: i64, y0: i64, x1: i64, y1: i64, color: i64, thickness: i64) -> ();
    gwindow__draw_circle = draw_circle_impl (window: i64, cx: i64, cy: i64, radius: i64, color: i64, filled: i64) -> ();
    gwindow__draw_text = draw_text_impl (window: i64, x: i64, y: i64, text: *const c_char, color: i64, size: i64) -> ();
    gwindow__present = present_impl (window: i64) -> ();
    gwindow__sleep_ms = sleep_ms_impl (milliseconds: i64) -> ();
    gwindow__label = label_impl (window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64;
    gwindow__button = button_impl (window: i64, text: *const c_char, x: i64, y: i64, width: i64, height: i64) -> i64;
    gwindow__entry = entry_impl (window: i64, x: i64, y: i64, width: i64, height: i64) -> i64;
    gwindow__widget_move = widget_move_impl (widget: i64, x: i64, y: i64, width: i64, height: i64) -> ();
    gwindow__widget_text = widget_text_impl (widget: i64) -> *mut c_char;
    gwindow__widget_set_text = widget_set_text_impl (widget: i64, text: *const c_char) -> ();
    gwindow__widget_set_enabled = widget_set_enabled_impl (widget: i64, enabled: i64) -> ();
    gwindow__widget_focus = widget_focus_impl (widget: i64) -> ();
    gwindow__frame = frame_impl (window: i64, x: i64, y: i64, width: i64, height: i64) -> i64;
    gwindow__widget_x = widget_x_impl (widget: i64) -> i64;
    gwindow__widget_y = widget_y_impl (widget: i64) -> i64;
    gwindow__widget_width = widget_width_impl (widget: i64) -> i64;
    gwindow__widget_height = widget_height_impl (widget: i64) -> i64;
    gwindow__window_width = window_width_impl (window: i64) -> i64;
    gwindow__window_height = window_height_impl (window: i64) -> i64;
    gwindow__place_below = place_below_impl (widget: i64, anchor: i64, gap: i64) -> ();
    gwindow__place_right = place_right_impl (widget: i64, anchor: i64, gap: i64) -> ();
    gwindow__center_in_window = center_in_window_impl (widget: i64, window: i64) -> ();
    window__set_window_title = set_window_title_impl (window: i64, title: *const c_char) -> i64;
    window__set_clipboard_text = set_clipboard_text_impl (text: *const c_char) -> i64;
    window__get_clipboard_text = get_clipboard_text_impl () -> *mut c_char;
}
