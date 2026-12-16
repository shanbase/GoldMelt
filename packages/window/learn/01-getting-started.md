# Lesson 1: windows without the pain

`window.open` creates a real window and returns a handle (an `i64`).
You draw on it, poll for events, and present frames. This lesson uses
only the safe, headless-friendly calls — run the full demos in
`examples/gui_widgets.gold` and `examples/snake.gold` to see real
windows.

```gold
import window

def main():
    print(window.set_window_title(0, "nope"))
    print(window.set_clipboard_text("copied") or true)
    print(len(window.get_clipboard_text()) >= 0)
    print(window.window_is_open(0))
```

Output:

```
0
1
1
0
```

Things to notice:

- Every call is safe on a bogus handle like `0`: it returns a failure
  answer instead of crashing.
- `set_clipboard_text` writes the system clipboard (here the result
  is combined with `or true` so the lesson never depends on whether
  another app currently owns the clipboard lock).
- In a real app, `window.frame(...)` starts a frame, `poll` fills an
  events array, and `window.present(...)` shows the canvas.

Next: [../doc/API.md](../doc/API.md) for every drawing and widget call.
