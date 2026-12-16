# Lesson 9: collections and interpolation

Arrays and text are where programs spend their time. This lesson adds
three everyday tools: loop over a collection directly, compare and
join arrays, and drop values straight into text.

## Loop over every element

`for v in collection:` visits each element — no index counting. Over
a string, `v` is each byte as a number:

```gold
def main():
    let total: i64 = 0
    for score in [10, 20, 30]:
        total += score
    print(total)
    for ch in "ab":
        print(ch)
```

Output:

```
60
97
98
```

`97` is the byte for `a`. Index loops (`for i in 0..len(xs):`) still
work whenever you need the position as well.

## Compare and join arrays

Arrays of the same element type can be compared element by element,
and joined with `+` into a new array:

```gold
def main():
    let scores: [i64] = [10, 20, 30]
    print(scores == [10, 20, 30])
    print(scores + [40] == [10, 20, 30, 40])
    let words: [str] = ["one", "two"]
    print(words + ["three"] == ["one", "two", "three"])
```

Output:

```
1
1
1
```

Joining `[str]` arrays clones the strings, so the result owns its own
copies. (Printing an array directly is rejected at check time — print
its elements or its `len` instead.)

## Text with holes in it

String interpolation puts expressions inside `{...}` in a string.
Holes can be any `str`, `i64`, `f64`, or `bool` expression — numbers
and booleans are converted for you (`true`/`false` for bools, just
like `to_str(true)`):

```gold
def main():
    let name: str = "Shan"
    let coins: i64 = 42
    print("hello {name}, you have {coins} coins")
    print("sum={coins + 8} ok={coins > 10}")
    print("{{literal braces}")
```

Output:

```
hello Shan, you have 42 coins
sum=50 ok=true
{literal braces}
```

Holes are full expressions, and a call in a hole can itself return
an interpolated string — that is how you nest. `{{` prints a single
literal brace; a lone `}` is just text. Interpolating an array is an error (E0239) —
print its elements or its `len` instead.

## Try it yourself

1. Sum the scores in `[5, 15, 25]` with a foreach loop, then print
   `"total is {total}"`.
2. Check whether `[1, 2] + [3]` equals `[1, 2, 3]`, and whether
   `["a"] + ["b"]` equals `["a", "b"]`.
3. Print a greeting with a name and an age interpolated, then print
   the same sentence using `+` and `to_str` instead. Compare which
   version you found easier to read.

## Growing and shrinking arrays

`push_i64(arr, v)` returns a new array with `v` appended (the
original is unchanged); `pop_i64(arr)` returns a new array without
the last element. There are `push_str`/`pop_str`, `push_f64`, and
`push_bool`/`pop_bool` twins:

```gold
def main():
    let xs: [i64] = push_i64([1, 2], 3)
    print(len(xs))
    print(xs[2])
    print(len(pop_i64(xs)))
```

Output:

```
3
3
2
```

## Maps: keyed values

A map literal `{"shan": 30, "gold": 2}` has type `{str: i64}` —
string keys, one homogeneous value type. Indexing a missing key
yields the zero value instead of trapping, assignment inserts or
replaces, and foreach iterates keys in insertion order:

```gold
def main():
    let ages: {str: i64} = {"shan": 30, "gold": 2}
    print(len(ages))
    print(ages["shan"])
    print(ages["missing"])
    ages["melt"] = 1
    print(len(ages))
    for k in ages:
        print(k)
```

Output:

```
2
30
0
3
shan
gold
melt
```

Start empty with `map_new_i64()` (an empty `{}` literal is an error,
like `[]`). `map_has_i64(m, k)`, `map_get_i64(m, k, fallback)`,
`map_set_i64(m, k, v)` (returns whether the key was newly inserted),
and `map_keys_i64(m)` give explicit control; the suffix matches the
map's value type.

The complete program is in `examples/collections.gold`; exact rules
are in the [language reference](../language-spec.md).
