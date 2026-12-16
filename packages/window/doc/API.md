# window API

Import: `import window` · Version 0.3.0 · Native (Rust) package

| Function | Signature | Also exported as |
| --- | --- | --- |
| `show_message` | `show_message(str, str) -> unit` | gwindow |
| `show_info` | `show_info(str, str) -> unit` | gwindow |
| `show_warning` | `show_warning(str, str) -> unit` | gwindow |
| `show_error` | `show_error(str, str) -> unit` | gwindow |
| `ask_yes_no` | `ask_yes_no(str, str) -> bool` | gwindow |
| `open_window` | `open_window(str, i64, i64) -> i64` | gwindow |
| `close_window` | `close_window(i64) -> unit` | gwindow |
| `window_is_open` | `window_is_open(i64) -> bool` | gwindow |
| `set_title` | `set_title(i64, str) -> unit` | gwindow |
| `event_none` | `event_none() -> i64` | gwindow |
| `event_quit` | `event_quit() -> i64` | gwindow |
| `event_key_down` | `event_key_down() -> i64` | gwindow |
| `event_key_up` | `event_key_up() -> i64` | gwindow |
| `event_mouse_down` | `event_mouse_down() -> i64` | gwindow |
| `event_mouse_up` | `event_mouse_up() -> i64` | gwindow |
| `event_mouse_move` | `event_mouse_move() -> i64` | gwindow |
| `event_resize` | `event_resize() -> i64` | gwindow |
| `event_command` | `event_command() -> i64` | gwindow |
| `event_char` | `event_char() -> i64` | gwindow |
| `event_wheel` | `event_wheel() -> i64` | gwindow |
| `poll` | `poll(i64, [i64]) -> i64` | gwindow |
| `event_x` | `event_x([i64]) -> i64` | gwindow |
| `event_y` | `event_y([i64]) -> i64` | gwindow |
| `event_key` | `event_key([i64]) -> i64` | gwindow |
| `event_button` | `event_button([i64]) -> i64` | gwindow |
| `event_mods` | `event_mods([i64]) -> i64` | gwindow |
| `event_widget` | `event_widget([i64]) -> i64` | gwindow |
| `key_down` | `key_down(i64, i64) -> bool` | gwindow |
| `modifiers` | `modifiers(i64) -> i64` | gwindow |
| `vk_left` | `vk_left() -> i64` | gwindow |
| `vk_up` | `vk_up() -> i64` | gwindow |
| `vk_right` | `vk_right() -> i64` | gwindow |
| `vk_down` | `vk_down() -> i64` | gwindow |
| `vk_space` | `vk_space() -> i64` | gwindow |
| `vk_enter` | `vk_enter() -> i64` | gwindow |
| `vk_escape` | `vk_escape() -> i64` | gwindow |
| `vk_backspace` | `vk_backspace() -> i64` | gwindow |
| `key_w` | `key_w() -> i64` | gwindow |
| `key_a` | `key_a() -> i64` | gwindow |
| `key_s` | `key_s() -> i64` | gwindow |
| `key_d` | `key_d() -> i64` | gwindow |
| `key_r` | `key_r() -> i64` | gwindow |
| `rgb` | `rgb(i64, i64, i64) -> i64` | gwindow |
| `clear` | `clear(i64, i64) -> unit` | gwindow |
| `fill_rect` | `fill_rect(i64, i64, i64, i64, i64, i64) -> unit` | gwindow |
| `draw_rect` | `draw_rect(i64, i64, i64, i64, i64, i64, i64) -> unit` | gwindow |
| `draw_line` | `draw_line(i64, i64, i64, i64, i64, i64, i64) -> unit` | gwindow |
| `draw_circle` | `draw_circle(i64, i64, i64, i64, i64, i64) -> unit` | gwindow |
| `draw_text` | `draw_text(i64, i64, i64, str, i64, i64) -> unit` | gwindow |
| `present` | `present(i64) -> unit` | gwindow |
| `sleep_ms` | `sleep_ms(i64) -> unit` | gwindow |
| `label` | `label(i64, str, i64, i64, i64, i64) -> i64` | gwindow |
| `button` | `button(i64, str, i64, i64, i64, i64) -> i64` | gwindow |
| `entry` | `entry(i64, i64, i64, i64, i64) -> i64` | gwindow |
| `widget_move` | `widget_move(i64, i64, i64, i64, i64) -> unit` | gwindow |
| `widget_text` | `widget_text(i64) -> str` | gwindow |
| `widget_set_text` | `widget_set_text(i64, str) -> unit` | gwindow |
| `widget_set_enabled` | `widget_set_enabled(i64, i64) -> unit` | gwindow |
| `widget_focus` | `widget_focus(i64) -> unit` | gwindow |
| `frame` | `frame(i64, i64, i64, i64, i64) -> i64` | gwindow |
| `widget_x` | `widget_x(i64) -> i64` | gwindow |
| `widget_y` | `widget_y(i64) -> i64` | gwindow |
| `widget_width` | `widget_width(i64) -> i64` | gwindow |
| `widget_height` | `widget_height(i64) -> i64` | gwindow |
| `window_width` | `window_width(i64) -> i64` | gwindow |
| `window_height` | `window_height(i64) -> i64` | gwindow |
| `place_below` | `place_below(i64, i64, i64) -> unit` | gwindow |
| `place_right` | `place_right(i64, i64, i64) -> unit` | gwindow |
| `center_in_window` | `center_in_window(i64, i64) -> unit` | gwindow |
| `open_file_dialog` | `open_file_dialog(str, str) -> str` | gwindow |
| `save_file_dialog` | `save_file_dialog(str, str) -> str` | gwindow |
| `set_window_title` | `set_window_title(i64, str) -> bool` | — |
| `set_clipboard_text` | `set_clipboard_text(str) -> bool` | — |
| `get_clipboard_text` | `get_clipboard_text() -> str` | — |

Signatures are generated from this package's `Gold.toml` (native) or `src/lib.gold` (pure Gold) — if they disagree, those files win.
Managed values (`str`, arrays) returned here are freshly allocated and owned by the caller; parameters borrow.
