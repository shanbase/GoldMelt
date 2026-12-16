# term

Terminal printing helpers that share the same stdio buffer as Gold's
own `print`, so ordering always matches: `say`, typed `show_*`
printers, blank lines, screen clearing, and ANSI colour helpers that
wrap a string in escape codes (returning a new string rather than
printing, so you compose first and print once).

```gold
import term

def main():
    print(term.red_text("hot"))
    print(term.bold_text("loud"))
    print(term.color_text("sky", 34))
```

Each line is printed wrapped in its ANSI escape codes (red, bold,
blue) — your terminal shows the colours, the reset code at the end
turns them off again.

- Full signatures: [doc/API.md](doc/API.md)
- Beginner lesson: [learn/01-getting-started.md](learn/01-getting-started.md)
