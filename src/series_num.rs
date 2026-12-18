use std::fmt;
use std::ops::{Add, AddAssign, Sub, SubAssign};

use crate::CycleNum;

/// A place in a cycle of `N` that is counted from 1: a month of 12, a weekday of 7, a day of
/// a year of 365. `N` may be anything from 1 to 65,535.
///
/// The cycle's length is part of the type, so a place among 27 cannot be mixed with a place
/// among 28 by mistake. Any whole number of places may be added or subtracted, however
/// large and in either direction. Like `Ring360` for angles, a series number remembers how many
/// times it has gone round: see [`rotations`](Self::rotations).
///
/// ```
/// use rotary_add::{SeriesNum, series_num};
///
/// let month = series_num!(11, 12);
/// assert_eq!((month + 3).value(), 2);
/// assert_eq!((month - 100).value(), 7);
/// // Counting inclusively, as in "the third month from November":
/// assert_eq!(month.nth(3).value(), 1);
/// assert_eq!(month.count_to(SeriesNum::new(1)), 3);
/// ```
///
/// The round count is kept in an `i64`. At the very ends of that range, where a sum no longer
/// fits, the place stays right and the count of rounds starts again: nothing panics, and
/// [`value`](Self::value) is never wrong.
///
/// Two series numbers are equal when they are the same place in the same round: 13 of 12 has the
/// value 1 but is not equal to 1 of 12. Use [`same_place`](Self::same_place) or compare
/// [`value`](Self::value) where the round should not count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SeriesNum<const N: u16> {
  /// Steps from the first place of the first round; negative before it.
  index: i64,
}

impl<const N: u16> SeriesNum<N> {
  /// A cycle needs at least one place: `SeriesNum<0>` does not compile.
  const HAS_PLACES: () = assert!(N > 0, "an SeriesNum needs a cycle of at least 1");

  /// The number of places in the cycle.
  pub const SIZE: u16 = N;

  /// From a number counted from 1. A number outside 1 to `N` is a place in another round:
  /// 13 of 12 is 1 a round later, and 0 of 12 is 12 a round earlier.
  pub const fn new(number: i64) -> Self {
    let () = Self::HAS_PLACES;
    Self { index: Self::index_of(number as i128 - 1) }
  }

  /// An index as it is stored. One that an `i64` cannot hold is brought to the same place in
  /// the first round, so that the place is kept and only the count of rounds is lost.
  const fn index_of(index: i128) -> i64 {
    if index >= i64::MIN as i128 && index <= i64::MAX as i128 {
      index as i64
    } else {
      index.rem_euclid(N as i128) as i64
    }
  }

  /// From a position counted from 0, such as an index into an array.
  pub const fn from_index(index: i64) -> Self {
    let () = Self::HAS_PLACES;
    Self { index }
  }

  /// The number of places in the cycle.
  pub const fn size(self) -> u16 {
    N
  }

  /// The number, from 1 to `N`.
  pub const fn value(self) -> u16 {
    self.index.rem_euclid(N as i64) as u16 + 1
  }

  /// The same place counted from 0, from 0 to `N - 1`: an index into an array of `N`.
  pub const fn index(self) -> usize {
    self.index.rem_euclid(N as i64) as usize
  }

  /// Whole rounds made: 0 for 1 to `N`, 1 for the `N` after them, -1 for the `N` before.
  pub const fn rotations(self) -> i64 {
    self.index.div_euclid(N as i64)
  }

  /// The steps from the first place of the first round, rounds included. Negative before it.
  pub const fn raw_index(self) -> i64 {
    self.index
  }

  /// The same place in the first round.
  pub const fn normalized(self) -> Self {
    Self { index: self.index.rem_euclid(N as i64) }
  }

  /// Whether this is the same place as `other`, whichever rounds they are in.
  pub const fn same_place(self, other: Self) -> bool {
    self.value() == other.value()
  }

  /// The `n`th place counting this one as the first: the 1st is this one, the 2nd the next.
  /// With 0 or a negative `n` the count runs backwards: the 0th is the one before.
  pub const fn nth(self, n: i64) -> Self {
    Self { index: Self::index_of(self.index as i128 + n as i128 - 1) }
  }

  /// How many places from this one forward to `other`, counting both: from 1 (the same
  /// place) to `N`. Rounds are ignored.
  pub const fn count_to(self, other: Self) -> u16 {
    (other.index as i128 - self.index as i128).rem_euclid(N as i128) as u16 + 1
  }

  /// The same position in a cycle of another length, as when the 27 lunar mansions are
  /// shared among 9 lords in turn: 10 of 27 is 1 of 9, a round later.
  pub const fn in_cycle_of<const M: u16>(self) -> SeriesNum<M> {
    SeriesNum::<M>::from_index(self.index)
  }

  /// The same place counted from 0: the 1st is place 0. The round is kept.
  pub const fn to_cycle_num(self) -> CycleNum<N> {
    CycleNum::<N>::from_series_num(self)
  }
}

/// The first place.
impl<const N: u16> Default for SeriesNum<N> {
  fn default() -> Self {
    Self::new(1)
  }
}

/// Shows the number, from 1 to `N`.
impl<const N: u16> fmt::Display for SeriesNum<N> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.value(), f)
  }
}

/// Moves forward by a number of places, or back if it is negative.
impl<const N: u16> Add<i64> for SeriesNum<N> {
  type Output = Self;

  fn add(self, steps: i64) -> Self {
    Self { index: Self::index_of(self.index as i128 + steps as i128) }
  }
}

/// Moves back by a number of places, or forward if it is negative.
impl<const N: u16> Sub<i64> for SeriesNum<N> {
  type Output = Self;

  fn sub(self, steps: i64) -> Self {
    Self { index: Self::index_of(self.index as i128 - steps as i128) }
  }
}

impl<const N: u16> AddAssign<i64> for SeriesNum<N> {
  fn add_assign(&mut self, steps: i64) {
    *self = *self + steps;
  }
}

impl<const N: u16> SubAssign<i64> for SeriesNum<N> {
  fn sub_assign(&mut self, steps: i64) {
    *self = *self - steps;
  }
}

/// The steps from `other` to this one, rounds included: negative if this one comes first.
/// A difference too large for an `i64`, which needs places near both ends of its range,
/// wraps round as `i64::wrapping_sub` does.
/// Two places are never added together: the sum of the 5th and the 3rd is not a place.
impl<const N: u16> Sub for SeriesNum<N> {
  type Output = i64;

  fn sub(self, other: Self) -> i64 {
    self.index.wrapping_sub(other.index)
  }
}

/// The number, from 1 to `N`.
impl<const N: u16> From<SeriesNum<N>> for u16 {
  fn from(series_num: SeriesNum<N>) -> u16 {
    series_num.value()
  }
}

/// An [`SeriesNum`] from a number counted from 1 and the length of its cycle:
/// `series_num!(1, 12)` is `SeriesNum::<12>::new(1)`.
///
/// The number may be any integer expression. The length must be known when compiling: a
/// literal or a constant of any integer type, from 1 to 65,535.
///
/// ```
/// use rotary_add::series_num;
///
/// const WEEKDAYS: u8 = 7;
/// let day: u8 = 6;
/// assert_eq!((series_num!(day, WEEKDAYS) + 2).value(), 1);
/// assert_eq!((series_num!(360, 365) + 10).value(), 5);
/// ```
#[macro_export]
macro_rules! series_num {
  ($number:expr, $size:expr) => {
    $crate::SeriesNum::<{ ($size) as u16 }>::new(($number) as i64)
  };
}
