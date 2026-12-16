# window

Native windows, canvas drawing, and widgets on Windows (via Win32,
double-buffered GDI), with terminal-friendly stubs elsewhere:
dialogs, file pickers, an event loop, canvas primitives, buttons and
entries, plus window titles and clipboard text.

```gold
import window

def main():
    print(window.set_window_title(0, "nope"))
    print(len(window.get_clipboard_text()) >= 0)
```

Output:

```
0
1
```

Handle `0` is not a real window, so setting its title safely fails
(`0`); the clipboard reads back as a (possibly empty) string.

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
- Runnable demos: `examples/gui_widgets.gold`, `examples/snake.gold`
