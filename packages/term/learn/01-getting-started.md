# Lesson 1: colour in the terminal

`say` and the `show_*` functions print exactly like `print`, but the
colour helpers return strings — wrap first, print where you like:

```gold
import term

def main():
    print(term.red_text("hot"))
    print(term.green_text("ok"))
    print(term.color_text("custom", 35))
    term.say("plain")
    term.blank_lines(1)
    print("done")
```

Output (colours shown as the terminal renders them):

```
hot          (red)
ok           (green)
custom       (magenta, code 35)
plain
(blank line)
done
```

Things to notice:

- `color_text(text, code)` takes any ANSI code; `red_text`,
  `green_text`, `yellow_text`, `blue_text`, and `bold_text` are the
  common shortcuts (31/32/33/34/1).
- The reset code `ESC[0m` is appended for you, so colour never leaks
  into the next line.

Next: [../doc/API.md](../doc/API.md).
