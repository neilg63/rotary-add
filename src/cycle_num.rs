use std::fmt;
use std::ops::{Add, AddAssign, Sub, SubAssign};

use crate::SeriesNum;

/// A place in a cycle of `N` that is counted from 0: a minute of 60, an hour of 24, a degree
/// of 360. `N` may be anything from 1 to 65,535.
///
/// It is the twin of [`SeriesNum`], which counts from 1. The cycle's length is part of the
/// type, any whole number of places may be added or subtracted, and a cycle number remembers how
/// many times it has gone round: see [`rotations`](Self::rotations), which is the carry into
/// the next larger unit.
///
/// ```
/// use rotary_add::{CycleNum, cycle_num};
///
/// let minute = cycle_num!(50, 60);
/// assert_eq!((minute + 25).value(), 15);
/// assert_eq!((minute + 25).rotations(), 1);   // an hour to carry
/// assert_eq!((minute - 100).value(), 10);
/// assert_eq!(minute.steps_to(CycleNum::new(5)), 15);
/// ```
///
/// Two cycle numbers are equal when they are the same place in the same round: 60 of 60 has the
/// value 0 but is not equal to 0 of 60. Use [`same_place`](Self::same_place) or compare
/// [`value`](Self::value) where the round should not count.
///
/// The round count is kept in an `i64`. At the very ends of that range, where a sum no longer
/// fits, the place stays right and the count of rounds starts again: nothing panics, and
/// [`value`](Self::value) is never wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CycleNum<const N: u16> {
  /// Steps from place 0 of the first round; negative before it.
  index: i64,
}

impl<const N: u16> CycleNum<N> {
  /// A cycle needs at least one place: `CycleNum<0>` does not compile.
  const HAS_PLACES: () = assert!(N > 0, "a CycleNum needs a cycle of at least 1");

  /// The number of places in the cycle.
  pub const SIZE: u16 = N;

  /// From a number counted from 0. A number outside 0 to `N - 1` is a place in another
  /// round: 60 of 60 is 0 a round later, and -1 of 60 is 59 a round earlier.
  pub const fn new(number: i64) -> Self {
    let () = Self::HAS_PLACES;
    Self { index: number }
  }

  /// A number as it is stored. One that an `i64` cannot hold is brought to the same place in
  /// the first round, so that the place is kept and only the count of rounds is lost.
  const fn number_of(number: i128) -> i64 {
    if number >= i64::MIN as i128 && number <= i64::MAX as i128 {
      number as i64
    } else {
      number.rem_euclid(N as i128) as i64
    }
  }

  /// The number of places in the cycle.
  pub const fn size(self) -> u16 {
    N
  }

  /// The number, from 0 to `N - 1`.
  pub const fn value(self) -> u16 {
    self.index.rem_euclid(N as i64) as u16
  }

  /// The same as a `usize`, for an index into an array of `N`.
  pub const fn index(self) -> usize {
    self.index.rem_euclid(N as i64) as usize
  }

  /// Whole rounds made: 0 for 0 to `N - 1`, 1 for the `N` after them, -1 for the `N` before.
  /// This is what carries into the next larger unit: 75 of 60 is 15 with 1 to carry.
  pub const fn rotations(self) -> i64 {
    self.index.div_euclid(N as i64)
  }

  /// The number as it was given or has become, rounds included. Negative before place 0.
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

  /// How many steps forward from this place to `other`: from 0 (the same place) to `N - 1`.
  /// Rounds are ignored.
  pub const fn steps_to(self, other: Self) -> u16 {
    (other.index as i128 - self.index as i128).rem_euclid(N as i128) as u16
  }

  /// The same position in a cycle of another length: minute 135 of 60 is hour-and-minute
  /// 135 of 1,440.
  pub const fn in_cycle_of<const M: u16>(self) -> CycleNum<M> {
    CycleNum::<M>::new(self.index)
  }

  /// The same place counted from 1: place 0 is the 1st. The round is kept.
  pub const fn to_series_num(self) -> SeriesNum<N> {
    SeriesNum::<N>::from_index(self.index)
  }

  /// The place a series number holds, counted from 0: the 1st is place 0. The round is kept.
  pub const fn from_series_num(series_num: SeriesNum<N>) -> Self {
    Self::new(series_num.raw_index())
  }
}

/// Place 0.
impl<const N: u16> Default for CycleNum<N> {
  fn default() -> Self {
    Self::new(0)
  }
}

/// Shows the number, from 0 to `N - 1`.
impl<const N: u16> fmt::Display for CycleNum<N> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.value(), f)
  }
}

/// Moves forward by a number of places, or back if it is negative.
impl<const N: u16> Add<i64> for CycleNum<N> {
  type Output = Self;

  fn add(self, steps: i64) -> Self {
    Self { index: Self::number_of(self.index as i128 + steps as i128) }
  }
}

/// Moves back by a number of places, or forward if it is negative.
impl<const N: u16> Sub<i64> for CycleNum<N> {
  type Output = Self;

  fn sub(self, steps: i64) -> Self {
    Self { index: Self::number_of(self.index as i128 - steps as i128) }
  }
}

impl<const N: u16> AddAssign<i64> for CycleNum<N> {
  fn add_assign(&mut self, steps: i64) {
    *self = *self + steps;
  }
}

impl<const N: u16> SubAssign<i64> for CycleNum<N> {
  fn sub_assign(&mut self, steps: i64) {
    *self = *self - steps;
  }
}

/// The steps from `other` to this one, rounds included: negative if this one comes first.
/// A difference too large for an `i64`, which needs places near both ends of its range,
/// wraps round as `i64::wrapping_sub` does.
impl<const N: u16> Sub for CycleNum<N> {
  type Output = i64;

  fn sub(self, other: Self) -> i64 {
    self.index.wrapping_sub(other.index)
  }
}

/// The number, from 0 to `N - 1`.
impl<const N: u16> From<CycleNum<N>> for u16 {
  fn from(cycle_num: CycleNum<N>) -> u16 {
    cycle_num.value()
  }
}

/// The same place counted from 1.
impl<const N: u16> From<CycleNum<N>> for SeriesNum<N> {
  fn from(cycle_num: CycleNum<N>) -> Self {
    cycle_num.to_series_num()
  }
}

/// The same place counted from 0.
impl<const N: u16> From<SeriesNum<N>> for CycleNum<N> {
  fn from(series_num: SeriesNum<N>) -> Self {
    CycleNum::from_series_num(series_num)
  }
}

/// A [`CycleNum`] from a number counted from 0 and the length of its cycle:
/// `cycle_num!(0, 60)` is `CycleNum::<60>::new(0)`.
///
/// The number may be any integer expression. The length must be known when compiling: a
/// literal or a constant of any integer type, from 1 to 65,535.
///
/// ```
/// use rotary_add::cycle_num;
///
/// const HOURS: u8 = 24;
/// let hour: u8 = 22;
/// assert_eq!((cycle_num!(hour, HOURS) + 6).value(), 4);
/// assert_eq!((cycle_num!(350, 360) + 20).value(), 10);
/// ```
#[macro_export]
macro_rules! cycle_num {
  ($number:expr, $size:expr) => {
    $crate::CycleNum::<{ ($size) as u16 }>::new(($number) as i64)
  };
}
