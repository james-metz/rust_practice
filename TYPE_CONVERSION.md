# Type conversion in Rust

Rust never converts between number types implicitly. `my_i32 + my_usize` is a
compile error, so you have to say which conversion you want.

## Which one do I use?

| Situation | Use | If the value doesn't fit |
|---|---|---|
| Always fits (`u8` to `u32`, `i32` to `i64`) | `from` / `into` | Can't happen |
| Might not fit (`usize` to `i32`, `i32` to `usize`) | `try_from` / `try_into` | You get an `Err` |
| You want truncation, or need floats | `as` | Silently changes the value |
| Text to number | `"42".parse::<i32>()` | You get an `Err` |

## `from` and `into`: conversions that always work

These are the same conversion, written from opposite ends:

```rust
let small: u8 = 200;

let a = u32::from(small);    // "make a u32 from this"
let b: u32 = small.into();   // "turn this into a u32"

assert_eq!(a, b);
```

- `Target::from(value)`: you name the **target** before the `::`.
- `value.into()`: you start with the **source**, and the compiler works out the
  target from context (here, the `: u32`).

They only exist for pairs where every possible value fits. There is no
`i32::from(some_usize)`, because a `usize` can be too big for an `i32`.

## `try_from` and `try_into`: conversions that might fail

This is the same pair, except that each returns a `Result`:

```rust
let n: usize = 5;

let a = i32::try_from(n);                // Result<i32, TryFromIntError>
let b: Result<i32, _> = n.try_into();    // the same thing

assert_eq!(a, Ok(5));
assert_eq!(b, Ok(5));

assert!(usize::try_from(-1_i32).is_err());   // usize can't be negative
```

### Where does the result go?

In C, you might pass a pointer to a destination: `convert(src, &dest)`. Rust
functions usually just **return** the new value. The "into" means "into another
*type*", not "into this memory location".

Simplified, the two signatures are:

```rust,ignore
fn try_from(value: Source) -> Result<Target, Error>   // called on the Target type
fn try_into(self)          -> Result<Target, Error>   // called on the source value
```

### How does `try_into` know the target type?

From how you use the result. Reading this one step at a time:

```rust
let items = vec!['a', 'b', 'c'];

let size: i32 = items
    .len()                         // usize
    .try_into()                    // Result<i32, _>
    .expect("too big for i32");    // i32, or panic

assert_eq!(size, 3);
```

`expect` has to produce an `i32` because of `let size: i32`, so `try_into` has to
produce a `Result<i32, _>`. Remove the `: i32` and, unless later code pins the
type down, the compiler reports "type annotations needed".

`try_from` names its target, so it needs no annotation. That makes it handy in
the middle of a larger expression:

```rust
let n: usize = 5;
let shifted = i32::try_from(n).expect("too big for i32") - 1;
assert_eq!(shifted, 4);
```

### A common mix-up: `i32::try_into(x)`

What goes before the `::` means something different for each function:

- `i32::try_from(x)`: convert `x` **to** an `i32`.
- `i32::try_into(x)`: convert `x`, which **is already** an `i32`, to something else.

So if `x` is a `usize`, `i32::try_into(x)` is a compile error:

```rust,compile_fail
let x: usize = 5;
let y: i32 = i32::try_into(x).unwrap();   // expected `i32`, found `usize`
```

Rule of thumb: write **`Type::try_from(value)`** or **`value.try_into()`**.

### Handling the `Result`

```rust
let n: i32 = -1;

// 1. Panic. Use when failure would mean a bug.
// let i = usize::try_from(n).expect("index should not be negative");

// 2. Fall back to a default.
let i = usize::try_from(n).unwrap_or(0);
assert_eq!(i, 0);

// 3. Branch. Use when failure is a normal case.
if let Ok(i) = usize::try_from(n) {
    println!("valid index {i}");
} else {
    println!("not a valid index");
}

// 4. Pass the error to the caller.
fn to_index(n: i32) -> Result<usize, std::num::TryFromIntError> {
    let i = usize::try_from(n)?;
    Ok(i)
}
assert!(to_index(n).is_err());
```

## `as`: always gives you something, maybe not what you wanted

`as` never fails. If an integer doesn't fit, it wraps or truncates silently:

```rust
let negative: i32 = -1;
assert_eq!(negative as usize, usize::MAX);   // a huge number

let big: i32 = 300;
assert_eq!(big as u8, 44);                   // 300 - 256

assert_eq!(3.99_f64 as i32, 3);              // floats drop the fraction
assert_eq!(-5.0_f64 as u32, 0);              // and clamp to the target's range
```

It is fine when you know the value fits, or when you want this behavior. It is
also the usual way to go from `usize` or `i64` to `f64`. Otherwise, prefer
`try_from`, which reports the problem.

## Why `usize` and `i32` keep colliding

Indexing and `.len()` use `usize`, which can't be negative. Offsets like `-1`
need a signed type. There are two common ways through:

1. **Convert to signed, do the math, check the range, convert back.**
2. **Stay in `usize`** and use methods that report out-of-range results:

```rust
let i: usize = 0;

assert_eq!(i.checked_sub(1), None);              // plain `i - 1` panics in debug builds
assert_eq!(i.checked_add_signed(-1), None);      // add a signed offset (an isize)
assert_eq!(i.checked_add_signed(1), Some(1));
```

`isize` is the signed type with the same width as `usize`, so it is often a more
natural choice than `i32` for offsets.

## Further reading

- [`From`](https://doc.rust-lang.org/std/convert/trait.From.html) and
  [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)
- [`as` cast rules](https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions)
