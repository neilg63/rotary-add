#![cfg_attr(feature = "num", doc = include_str!("../README.md"))]

mod cycle;
#[cfg(feature = "num")]
mod cycle_num;
#[cfg(feature = "num")]
mod series_num;
#[cfg(feature = "num")]
mod place;

/// CycleAdd works on range from 0 to a specified modulus. The max value is 1 less than the modulus
/// with a 0-based system (e.g. minutes in an hour)
/// and the same as the modulus with a 1-based system (e.g. months in a year).
pub use cycle::*;
/// SeriesNum is a place in a 1-based cycle whose length is part of its type.
/// It needs the `num` feature, which is on by default.
#[cfg(feature = "num")]
pub use series_num::SeriesNum;
/// CycleNum is its twin for a 0-based cycle, in the same feature.
#[cfg(feature = "num")]
pub use cycle_num::CycleNum;
/// Place turns a plain integer into a SeriesNum or a CycleNum, in the same feature.
#[cfg(feature = "num")]
pub use place::Place;
