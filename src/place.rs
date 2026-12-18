use crate::{CycleNum, SeriesNum};

/// Turns a plain integer into a place in a cycle. The cycle's length is given in the type:
/// either by what the result is assigned to, or between `::<` and `>` after the method.
///
/// The `to_` methods take the integer as the number the type itself counts with.
/// `as_series_num` takes it as an index counted from 0.
///
/// | Call | Result | The same as |
/// |------|--------|-------------|
/// | `4.to_series_num::<12>()` | the 4th place | `SeriesNum::<12>::new(4)` |
/// | `4.as_series_num::<12>()` | the 5th place | `SeriesNum::<12>::from_index(4)` |
/// | `3.to_cycle_num::<12>()` | place 3 | `CycleNum::<12>::new(3)` |
///
/// A cycle number is already counted from 0, so it has no separate `as_` method.
/// A cycle number of a cycle of `N` runs from 0 to `N - 1`.
///
/// ```
/// use rotary_add::{CycleNum, SeriesNum, Place};
///
/// let month: SeriesNum<12> = 4.to_series_num();
/// assert_eq!(month.value(), 4);
/// assert_eq!(4.as_series_num::<12>().value(), 5);
/// assert_eq!(3.to_cycle_num::<12>(), CycleNum::new(3));
/// assert_eq!((-1i8).to_cycle_num::<12>().value(), 11);
/// ```
///
/// It is implemented for `u8`, `u16`, `u32`, `i8`, `i16`, `i32` and `i64`.
pub trait Place: Copy {
  /// The place with this number, counted from 1: `SeriesNum::new`.
  fn to_series_num<const N: u16>(self) -> SeriesNum<N>;

  /// The place at this index, counted from 0, as a series number: `SeriesNum::from_index`.
  /// Index 4 is the 5th place.
  fn as_series_num<const N: u16>(self) -> SeriesNum<N>;

  /// The place with this number, counted from 0: `CycleNum::new`.
  fn to_cycle_num<const N: u16>(self) -> CycleNum<N>;
}

/// Implements [`Place`] for the integer types that an `i64` holds whole.
macro_rules! impl_place {
  ($($t:ty),*) => {$(
    impl Place for $t {
      fn to_series_num<const N: u16>(self) -> SeriesNum<N> {
        SeriesNum::new(self as i64)
      }

      fn as_series_num<const N: u16>(self) -> SeriesNum<N> {
        SeriesNum::from_index(self as i64)
      }

      fn to_cycle_num<const N: u16>(self) -> CycleNum<N> {
        CycleNum::new(self as i64)
      }
    }
  )*};
}

impl_place!(u8, u16, u32, i8, i16, i32, i64);
