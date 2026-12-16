# Lesson 2 — Functions and decisions

A function is a reusable block with a name. List its inputs in
parentheses, each with a type — `i64` is a whole number — and say what
kind it hands back with `-> type:` after the name. Inside `main` you
*call* the function with values in parentheses:

```gold
def add(a: i64, b: i64) -> i64:
    return a + b

def square(value: i64) -> i64:
    return value * value

def main():
    print(add(10, 20))
    print(square(9))
    print(add(square(3), 1))
```

Output:

```text
30
81
10
```

`return` hands a value back to the caller and ends the function.
Parameter types are written out loud because, unlike a `let`, Gold has
no value there to infer them from. A function without `-> type` hands
back nothing (`unit`, Gold's word for "no value").

## Functions that call themselves

A function may call itself; that is **recursion**, and it is how Gold
expresses "do the smaller version of this problem first". Factorial
means `5! = 5 × 4 × 3 × 2 × 1`:

```gold
def factorial(n: i64) -> i64:
    if n <= 1:
        return 1
    return n * factorial(n - 1)

def main():
    print(factorial(5))
    print(factorial(0))
```

Output:

```text
120
1
```

Read it out loud: "to compute factorial of `n`, if `n` is 1 or less just
answer 1; otherwise answer `n` times factorial of the next smaller
number." Every recursive function needs such a stopping case, or it
calls itself forever.

## Choosing with if, elif, else

`if` runs its block when its condition is `true`. `elif` offers another
chance ("else if"), and `else` catches everything left over:

```gold
def grade(score: i64) -> str:
    if score >= 90:
        return "excellent"
    elif score >= 50:
        return "passed"
    else:
        return "try again"

def main():
    print(grade(95))
    print(grade(50))
    print(grade(12))
    # A while loop with a counter: repeat while the condition holds.
    let total = 0
    let n = 1
    while n <= 5:
        total = total + n
        n = n + 1
    print(total)
```

Output:

```text
excellent
passed
try again
15
```

The counter pattern is the shape of most loops you will write by hand:
a counter starts somewhere, the body refills it
(`n = n + 1`), and the condition decides when to stop. Conditions must
be `bool` values — `true`/`false` answers, compared with `==`, `!=`,
`<`, `<=`, `>`, `>=`.

## and, or, not — and a useful rescue

Booleans combine with `and`, `or`, and `not`. Gold evaluates them
**lazily**: for `a and b` it checks `a` first and only evaluates `b` if
`a` is true; for `a or b` it stops as soon as `a` is true. This
short-circuit is not a curiosity — it lets you guard a dangerous
operation behind a safe check:

```gold
def main():
    let denominator = 0
    # If denominator is 0, the division is never evaluated.
    if denominator != 0 and 100 / denominator > 1:
        print("big")
    else:
        print("skipped-safely")
    # Same rescue with or: the left side is already true.
    if denominator == 0 or 100 / denominator > 1:
        print("also-safe")
```

Output:

```text
skipped-safely
also-safe
```

Try removing the guard in a scratch copy to see the crash for yourself
(type the edited program into a *new* file; dividing by zero traps at
runtime). Guard first, compute second — that ordering is the lesson.

## Try it

- Add a `cube` function and print `cube(3)`.
- Change the factorial stopping case from `n <= 1` to `n <= 0` and
  check that `factorial(5)` is unchanged but `factorial(0)` still works.
- Add a grade band: scores from 50 to 69 return `"passed"`, 70 and up
  return `"good"`. Test 69, 70, and 89.
- Rewrite the `while` counter as a countdown from 5 to 1 and print each
  step.

Next: [Lesson 3 — loops and arrays](03-loops-and-arrays.md).
