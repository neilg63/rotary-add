[![Mirror](https://img.shields.io/badge/mirror-github-blue)](https://github.com/neilg63/rotary-add)
[![Crates.io](https://img.shields.io/crates/v/rotary-add.svg)](https://crates.io/crates/rotary-add)
[![Docs.rs](https://docs.rs/rotary-add/badge.svg)](https://docs.rs/rotary-add)

# Rotary Add: arithmetic for numbered cycles

`rotary-add` does addition and subtraction within a cycle of any length that you choose: 7 weekdays, 12 months, 27 lunar mansions, 60 minutes, 360 degrees. Results go round the cycle instead of overflowing or underflowing, whether the cycle counts from 1 or from 0.

It has two parts:

| Part | What it is | Use it for |
|------|------------|------------|
| [`SeriesNum<N>`](#seriesnum-a-place-in-a-1-based-cycle) and [`CycleNum<N>`](#cyclenum-a-place-in-a-0-based-cycle) | types for a place in a cycle of `N`, counted from 1 or from 0 | [your own sequences](#custom-sequences), with `+` and `-`, inclusive counting and a count of rounds |
| [`CycleAdd`](#extension-methods-for-u8-u16-and-u32) | extension methods on `u8`, `u16` and `u32` | one-off sums on plain integers: `22u8.cycle_add(6, 24)` |

```rust
use rotary_add::{CycleAdd, SeriesNum};

type Month = SeriesNum<12>;
assert_eq!((Month::new(11) + 3).value(), 2);    // November + 3 = February

assert_eq!(11u8.series_add(3, 12), 2);          // the same sum on a plain u8
```

## Installation

```toml
[dependencies]
rotary-add = "0.3"
```

```rust
use rotary_add::{CycleAdd, CycleNum, Place, SeriesNum};
```

## Custom sequences

A sequence of your own is a type alias. Give it a name, say whether it counts from 1 (`SeriesNum`) or from 0 (`CycleNum`), and give its length, from 1 to 65,535:

```rust
use rotary_add::{CycleNum, SeriesNum};

type Weekday = SeriesNum<7>;      // 1 = Monday to 7 = Sunday
type Mansion = SeriesNum<27>;     // the 27 lunar mansions
type Degree = CycleNum<360>;      // 0 to 359

assert_eq!((Weekday::new(5) + 10).value(), 1);     // ten days after a Friday is a Monday
assert_eq!((Mansion::new(25) + 5).value(), 3);
assert_eq!((Degree::new(350) + 20).value(), 10);
```

The length may also be a named constant:

```rust
use rotary_add::SeriesNum;

const SIGNS: u16 = 12;
type Sign = SeriesNum<SIGNS>;

assert_eq!((Sign::new(12) + 1).value(), 1);
```

### Creating values

The alias carries the length, so it is never repeated:

```rust
use rotary_add::{Place, SeriesNum};

type Weekday = SeriesNum<7>;

let a = Weekday::new(3);                 // from the number, counted from 1
let b = Weekday::from_index(2);          // from an index, counted from 0
let c: Weekday = 3.to_series_num();      // from a plain integer
assert!(a == b && b == c);

assert_eq!(Weekday::default().value(), 1);
assert_eq!(Weekday::SIZE, 7);
```

### Using them in formulas

Any amount may be added or subtracted, in either direction. `index()` gives a position for looking up a table, and functions can ask for the sequence by name:

```rust
use rotary_add::SeriesNum;

type Weekday = SeriesNum<7>;
const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn name(day: Weekday) -> &'static str {
  NAMES[day.index()]
}

let saturday = Weekday::new(6);
assert_eq!(name(saturday + 2), "Mon");
assert_eq!(name(saturday - 100), "Thu");
assert_eq!(saturday.nth(3).value(), 1);                 // the 3rd day counting Saturday as the 1st
assert_eq!(saturday.count_to(Weekday::new(1)), 3);      // Saturday to Monday, counting both
```

### Keeping sequences apart

Sequences of different lengths are different types, so they cannot be mixed by mistake:

```rust,compile_fail
use rotary_add::SeriesNum;

type Mansion = SeriesNum<27>;
type Sign = SeriesNum<12>;

let steps = Mansion::new(1) - Sign::new(1); // does not compile
```

An alias is only a name, though: two aliases of the same length are the same type. To keep them apart as well, wrap the number in a struct of your own:

```rust
use rotary_add::CycleNum;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Minute(CycleNum<60>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Second(CycleNum<60>);

impl Second {
  fn plus(self, seconds: i64) -> (Minute, Second) {
    let sum = self.0 + seconds;
    (Minute(CycleNum::new(sum.rotations())), Second(sum.normalized()))
  }
}

let (minutes, seconds) = Second(CycleNum::new(50)).plus(100);
assert_eq!((minutes.0.value(), seconds.0.value()), (2, 30));
```

## SeriesNum: a place in a 1-based cycle

`SeriesNum<N>` is a number from `1` to `N` that knows the length of its cycle. `N` may be anything from 1 to 65,535, so months, lunar mansions, degrees of a circle and days of a year all fit. Use it when a formula adds and subtracts arbitrary amounts, or counts from one place to another.

```rust
use rotary_add::{series_num, SeriesNum};

let month = series_num!(11, 12);            // the same as SeriesNum::<12>::new(11)
assert_eq!((month + 3).value(), 2);      // November + 3 = February
assert_eq!((month - 100).value(), 7);    // any amount, in either direction
assert_eq!((month + -3).value(), 8);

type Weekday = SeriesNum<7>;
assert_eq!(Weekday::new(6).value(), 6);
```

The length is part of the type, so two different cycles [cannot be mixed by mistake](#keeping-sequences-apart).

In `series_num!(number, size)` the number may be any integer expression. The size must be a literal or a constant, of any integer type, from 1 to 65,535.

| Method | Result |
|--------|--------|
| `value()` | the number, `1..=N`, as a `u16` |
| `index()` | the same place counted from 0, for indexing an array of `N` |
| `rotations()` | whole rounds made; negative before the first |
| `nth(n)` | the `n`th place, counting this one as the first |
| `count_to(other)` | places from this one forward to `other`, counting both, `1..=N` |
| `in_cycle_of::<M>()` | the same position in a cycle of another length |
| `same_place(other)` | whether the values match, whatever the rounds |
| `normalized()` | the same place in the first round |
| `raw_index()` | steps from the first place of the first round |
| `to_cycle_num()` | the same place counted from 0 |

### Operators

| Expression | Result | Meaning |
|------------|--------|---------|
| `place + n`, `place - n` | `SeriesNum<N>` | move by `n` places; `n` is an `i64` and may be negative |
| `place += n`, `place -= n` | | the same, in place |
| `a - b` | `i64` | signed steps from `b` to `a`, rounds included |

Two places cannot be added together, because the sum of the 5th and the 3rd is not a place.

### Inclusive counting

Many traditional rules count the starting place as the first. `nth` and `count_to` do this, so the code can use the same number as the rule:

```rust
use rotary_add::SeriesNum;

type Month = SeriesNum<12>;
let november = Month::new(11);

assert_eq!(november.nth(1), november);              // the 1st from November is November
assert_eq!(november.nth(3).value(), 1);             // the 3rd is January
assert_eq!(november.count_to(Month::new(1)), 3);    // November to January is 3
```

### Rounds

Like [Ring360](https://crates.io/crates/ring360), a `SeriesNum` remembers how many times it has gone round. A number outside `1..=N` is a place in another round.

```rust
use rotary_add::SeriesNum;

type Month = SeriesNum<12>;
let next_january = Month::new(13);

assert_eq!(next_january.value(), 1);
assert_eq!(next_january.rotations(), 1);
assert_eq!(Month::new(0).value(), 12);              // the December before
assert_ne!(next_january, Month::new(1));            // equality includes the round
assert!(next_january.same_place(Month::new(1)));
```

### Extreme values

The round count is an `i64`. If a sum goes past the end of that range, the place is still right and the count of rounds starts again. Nothing panics, in debug or release builds.

```rust
use rotary_add::SeriesNum;

let last = SeriesNum::<12>::from_index(i64::MAX);   // place 8
assert_eq!((last + 1).value(), 9);
assert_eq!((last + 1).rotations(), 0);
```

The difference of two places, `a - b`, is a count of steps. If it is too large for an `i64` it wraps, as `i64::wrapping_sub` does.

### Changing cycle

`in_cycle_of` keeps the position and changes the cycle's length, as when 27 places are shared among 9 in turn:

```rust
use rotary_add::SeriesNum;

let tenth: SeriesNum<9> = SeriesNum::<27>::new(10).in_cycle_of();
assert_eq!(tenth.value(), 1);
assert_eq!(tenth.rotations(), 1);
```

## CycleNum: a place in a 0-based cycle

`CycleNum<N>` is the twin of `SeriesNum<N>` for cycles that start at zero: a number from `0` to `N - 1` that knows the length of its cycle. Use it for minutes, hours, degrees and other units that count from nought.

```rust
use rotary_add::{cycle_num, CycleNum};

let minute = cycle_num!(50, 60);          // the same as CycleNum::<60>::new(50)
assert_eq!((minute + 25).value(), 15);
assert_eq!((minute - 100).value(), 10);  // any amount, in either direction

type Degree = CycleNum<360>;
assert_eq!((Degree::new(350) + 20).value(), 10);
```

It works as `SeriesNum` does: the length is part of the type, `cycle_num!(number, size)` takes any integer expression and a constant size from 1 to 65,535, rounds are remembered, and nothing panics at the ends of the range.

| Method | Result |
|--------|--------|
| `value()` | the number, `0..N`, as a `u16` |
| `index()` | the same as a `usize`, for indexing an array of `N` |
| `rotations()` | whole rounds made; negative before the first |
| `steps_to(other)` | steps from this one forward to `other`, `0..N` |
| `in_cycle_of::<M>()` | the same position in a cycle of another length |
| `same_place(other)` | whether the values match, whatever the rounds |
| `normalized()` | the same place in the first round |
| `raw_index()` | the number as it stands, rounds included |
| `to_series_num()` | the same place counted from 1 |

The operators are the same as `SeriesNum`'s: `place + n`, `place - n`, `+=`, `-=`, and `a - b` for the signed steps between two places.

`CycleNum` has no `nth` or `count_to`. Counting that includes the starting place belongs to 1-based series; from zero, `place + n` and `steps_to` say the same thing directly.

### Carrying into a larger unit

`rotations()` is the carry. Each unit takes the rounds of the one below it:

```rust
use rotary_add::CycleNum;

// 100,000 seconds is 1 day, 3 hours, 46 minutes and 40 seconds
let seconds = CycleNum::<60>::new(100_000);
let minutes = CycleNum::<60>::new(seconds.rotations());
let hours = CycleNum::<24>::new(minutes.rotations());

assert_eq!(hours.rotations(), 1);
assert_eq!((hours.value(), minutes.value(), seconds.value()), (3, 46, 40));
```

### Between CycleNum and SeriesNum

Both describe the same places: place 0 is the 1st. Converting keeps the round and makes the step between the two ways of counting visible in code.

```rust
use rotary_add::{cycle_num, series_num, CycleNum, SeriesNum};

assert_eq!(cycle_num!(0, 12).to_series_num(), series_num!(1, 12));
assert_eq!(series_num!(12, 12).to_cycle_num(), cycle_num!(11, 12));

// JavaScript's months count from 0, calendar months from 1
let december: SeriesNum<12> = CycleNum::<12>::new(11).into();
assert_eq!(december.value(), 12);
```

### From plain integers

The `Place` trait gives `u8`, `u16`, `u32`, `i8`, `i16`, `i32` and `i64` three methods. The cycle's length goes in the type: either the type the result is assigned to, or between `::<` and `>` after the method name.

| Call | Result | The same as |
|------|--------|-------------|
| `4.to_series_num::<12>()` | the 4th place | `SeriesNum::<12>::new(4)` |
| `4.as_series_num::<12>()` | the 5th place | `SeriesNum::<12>::from_index(4)` |
| `3.to_cycle_num::<12>()` | place 3 | `CycleNum::<12>::new(3)` |

`to_` reads the integer as the number the type itself counts with. `as_series_num` reads it as an index counted from 0. A cycle number is already counted from 0, so it has no separate `as_` method: a cycle number of a cycle of `N` runs from `0` to `N - 1`.

```rust
use rotary_add::{CycleNum, SeriesNum, Place};

let month: SeriesNum<12> = 4.to_series_num();        // length from the type
assert_eq!(month.value(), 4);
assert_eq!(4.as_series_num::<12>().value(), 5);    // length from the call
assert_eq!(3.to_cycle_num::<12>(), CycleNum::new(3));
assert_eq!((11.to_series_num::<12>() + 3).value(), 2);
```

The length cannot be an ordinary argument, as in `4.as_series_num(12)`, because it is part of the result's type and has to be known when compiling.

## Extension methods for `u8`, `u16` and `u32`

The `CycleAdd` trait adds the same arithmetic to plain unsigned integers, for when a type of its own is more than the job needs. The cycle's length is the last argument of each call.

| Cycle type | Values | Methods | Typical uses |
|------------|--------|---------|--------------|
| **0-based** | `0` to `base - 1` | `cycle_add`, `cycle_sub` | 24-hour clock (0–23), minutes (0–59), degrees (0–359), array indices |
| **1-based** | `1` to `limit` | `series_add`, `series_sub`, `series_mod` | months (1–12), weekdays (1–7), 12-hour clock (1–12), days of the month |

The length is the **number of values in the cycle**: `24` for hours, `12` for months, `7` for weekdays. In a 0-based cycle the highest value is one less than this number. In a 1-based cycle the highest value equals it.

### 0-based cycles: `cycle_add` and `cycle_sub`

Use these when the cycle starts at zero. They work like `(a + b) % base`, but `cycle_sub` never underflows.

```rust
use rotary_add::CycleAdd;

// 24-hour clock: 22:00 + 6 hours = 04:00
assert_eq!(22u8.cycle_add(6, 24), 4);

// 24-hour clock: 03:00 - 5 hours = 22:00
assert_eq!(3u8.cycle_sub(5, 24), 22);

// Minutes: 50 + 25 minutes = 15 minutes past the next hour
assert_eq!(50u8.cycle_add(25, 60), 15);

// Compass bearings (u16, since 359 does not fit in a u8)
assert_eq!(350u16.cycle_add(20, 360), 10);
assert_eq!(10u16.cycle_sub(20, 360), 350);
```

### 1-based cycles: `series_add`, `series_sub` and `series_mod`

Many everyday sequences start at 1. With plain modular arithmetic, December (12) plus one month gives `13 % 12 = 1`, which is correct. But December itself gives `12 % 12 = 0`, which is not a month. The `series_*` methods keep every result between `1` and `limit`.

```rust
use rotary_add::CycleAdd;

// Months (1 = January, 12 = December)
assert_eq!(11u8.series_add(1, 12), 12); // November + 1 = December
assert_eq!(12u8.series_add(1, 12), 1);  // December + 1 = January
assert_eq!(3u8.series_sub(3, 12), 12);  // March - 3 = December

// Weekdays (1 = Monday, 7 = Sunday)
assert_eq!(6u8.series_add(2, 7), 1);    // Saturday + 2 days = Monday
assert_eq!(2u8.series_sub(6, 7), 3);    // Tuesday - 6 days = Wednesday

// 12-hour clock: 11 o'clock + 3 hours = 2 o'clock
assert_eq!(11u8.series_add(3, 12), 2);
```

`series_mod` maps any value onto the 1-based cycle. It works like `%`, except that an exact multiple of the limit returns the limit rather than `0`:

```rust
use rotary_add::CycleAdd;

assert_eq!(13u8.series_mod(12), 1);  // month 13 -> January
assert_eq!(24u8.series_mod(12), 12); // month 24 -> December (not 0)
assert_eq!(0u8.series_mod(12), 12);  // 0 -> December
```

#### How the two kinds relate

For a value `x` in `1..=limit`, the 1-based methods give the same result as shifting down to 0-based, applying the 0-based method, and shifting back up:

```rust
use rotary_add::CycleAdd;

let (x, n, limit) = (5u8, 9u8, 7u8);
assert_eq!(x.series_add(n, limit), (x - 1).cycle_add(n, limit) + 1);
assert_eq!(x.series_sub(n, limit), (x - 1).cycle_sub(n, limit) + 1);
```

If your data uses 1-based numbering, use the `series_*` methods and avoid converting by hand.

### Input ranges

Every method accepts any receiver and any offset. Each is reduced to the cycle first, and sums are made in the next larger type, so nothing overflows or underflows.

| Method | Receiver (`self`) | Offset (`other`) | Result |
|--------|-------------------|------------------|--------|
| `cycle_add(other, base)` | any | any | `0..base` |
| `cycle_sub(other, base)` | any | any | `0..base` |
| `series_add(other, limit)` | any | any | `1..=limit` |
| `series_sub(other, limit)` | any | any | `1..=limit` |
| `series_mod(limit)` | any | — | `1..=limit` |

```rust
use rotary_add::CycleAdd;

assert_eq!(3u16.series_sub(100, 7), 1);  // Wednesday - 100 days = Monday
assert_eq!(3u8.cycle_sub(200, 24), 19);  // 03:00 - 200 hours = 19:00
```

Two cases to know:

- In a 1-based series, a receiver of `0` is the place before `1`, which is the limit: `0u8.series_add(1, 12)` is `1`.
- A receiver outside the cycle is reduced to it: `27u8.cycle_sub(0, 27)` is `0`.

`base` and `limit` must be greater than `0`. A value of `0` panics, as division by zero does.

## Feature

`SeriesNum`, `CycleNum`, `Place`, `series_num!` and `cycle_num!` are in the `num` feature, which is on by default. To use only the `CycleAdd` trait:

```toml
[dependencies]
rotary-add = { version = "0.3", default-features = false }
```

## Why not `wrapping_add` or `%`?

- `wrapping_add` and `wrapping_sub` wrap only at the type's own size (256 for `u8`, 65,536 for `u16`, and so on). They cannot wrap at 24, 60 or 360.
- `(a + b) % base` can overflow if `a + b` exceeds the type's maximum. `cycle_add` adds in the next larger type (`u8` → `u16`, `u16` → `u32`, `u32` → `u64`), so it does not overflow.
- `(a - b) % base` underflows whenever `b > a`. `cycle_sub` handles this case, for any `b`.
- `%` cannot produce a 1-based result. The `series_*` methods can.

## Related crates

[Ring360](https://crates.io/crates/ring360) handles floating-point angles on a 360° circle. `rotary-add` is its counterpart for whole numbers. It is intended for:

- Calendar and clock arithmetic
- Cryptography and encoding/decoding, where values cycle within a fixed alphabet or block size
- Metrology
- Building blocks for other crates

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENCE-APACHE](LICENCE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENCE-MIT](LICENCE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Changelog

### 0.3.0
- Added `SeriesNum<N>` and `CycleNum<N>` for places in 1-based and 0-based cycles of up to 65,535, with the `series_num!` and `cycle_num!` macros and the `Place` trait for plain integers. They are in the `num` feature, which is on by default.
- `cycle_sub`, `series_add` and `series_sub` accept any receiver and any offset. Results for inputs within the ranges documented for 0.2 are unchanged.

### 0.2.2
- Relicensed under MIT OR Apache-2.0. Versions 0.2.1 and earlier were published under GPL-2.0-or-later WITH Bison-exception-2.2.

### 0.2.0
- Removed `rotary_add` and `rotary_sub`, which duplicated `wrapping_add` and `wrapping_sub`.
- Arguments are passed by value.

### 0.1.2
- Added `series_add`, `series_sub` and `series_mod` for 1-based cycles.
