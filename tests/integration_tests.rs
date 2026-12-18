use rotary_add::*;

#[test]
fn test_cycle_add_u8() {
  // Addition of 35 and 29 with base 60 should overflow to 4
  let num_1: u8 = 35;
  let num_2: u8 = 29;
  let result = num_1.cycle_add(num_2, 60);
  let expected = 4;
  assert_eq!(result, expected);
}

#[test]
fn test_cycle_sub_u16() {
  // Subtracting 24,000 from 20,000 with base 16,384 (2 ^ 14) ) should overflow to 12,384
  let num_1: u16 = 20_000;
  let num_2: u16 = 24_000;
  let base: u16 = 16_384;
  let result = num_1.cycle_sub(num_2, base);
  let expected = 12_384;
  assert_eq!(result, expected);
}

#[test]
fn test_cycle_add_u32() {
  // Subtracting 24,000 from 20,000 with base 16,384 (2 ^ 14) ) should overflow to 12,384
  let num_1: u32 = 15_000_000;
  let num_2: u32 = 4_000_000;
  let base: u32 = 16_777_216; // 2 ^ 14
  let result = num_1.cycle_add(num_2, base);
  let expected = 2222784;
  assert_eq!(result, expected);
}


#[test]
fn test_series_add_u8() {
  // Adding 6 + 2 with a series of 1 to 7 (e.g. weekdays) should yield 1
  let num_1: u8 = 6;
  let num_2: u8 = 2;
  let result = num_1.series_add(num_2, 7);
  let expected = 1;
  assert_eq!(result, expected);
}

#[test]
fn test_series_sub_u8() {
  // Subtracting 6 from 2 with a series of 1 to 7 (e.g. weekdays) should yield 3
  let num_1: u8 = 2;
  let num_2: u8 = 6;
  let result = num_1.series_sub(num_2, 7);
  let expected = 3;
  assert_eq!(result, expected);
}


#[test]
fn test_series_mod_u8() {
  // 10 mod 7 should equal 3 with a series of 1 to 7
  let num_1: u8 = 10;
  let result = num_1.series_mod(7);
  let expected = 3;
  assert_eq!(result, expected);

  // 7 mod 7 should equal 7 with a series of 1 to 7
  // with a 0-based index, it would equal 0
  let num_2: u8 = 7;
  let result = num_2.series_mod(7);
  let expected = 7;
  assert_eq!(result, expected);
}

/// What each method should give, worked out with signed numbers too wide to overflow.
fn expected(method: &str, value: u64, other: u64, size: u64) -> u64 {
  let (value, other, size) = (value as i128, other as i128, size as i128);
  (match method {
    "cycle_add" => (value + other).rem_euclid(size),
    "cycle_sub" => (value - other).rem_euclid(size),
    "series_add" => (value - 1 + other).rem_euclid(size) + 1,
    "series_sub" => (value - 1 - other).rem_euclid(size) + 1,
    _ => (value - 1).rem_euclid(size) + 1,
  }) as u64
}

macro_rules! check_all {
  ($t:ty, $value:expr, $other:expr, $size:expr) => {{
    let (value, other, size): ($t, $t, $t) = ($value, $other, $size);
    let wide = |method| expected(method, value as u64, other as u64, size as u64);
    assert_eq!(value.cycle_add(other, size) as u64, wide("cycle_add"), "{value}.cycle_add({other}, {size})");
    assert_eq!(value.cycle_sub(other, size) as u64, wide("cycle_sub"), "{value}.cycle_sub({other}, {size})");
    assert_eq!(value.series_add(other, size) as u64, wide("series_add"), "{value}.series_add({other}, {size})");
    assert_eq!(value.series_sub(other, size) as u64, wide("series_sub"), "{value}.series_sub({other}, {size})");
    assert_eq!(value.series_mod(size) as u64, wide("series_mod"), "{value}.series_mod({size})");
  }};
}

#[test]
fn test_every_u8_input() {
  // Every receiver and every amount, for every size of cycle a u8 can have
  for size in 1..=u8::MAX {
    for value in 0..=u8::MAX {
      for other in 0..=u8::MAX {
        check_all!(u8, value, other, size);
      }
    }
  }
}

#[test]
fn test_u16_and_u32_extremes() {
  let edges_16 = [0, 1, 2, 6, 7, 8, 359, 360, 361, 32_767, 32_768, u16::MAX - 1, u16::MAX];
  for size in edges_16.into_iter().filter(|size| *size > 0) {
    for value in edges_16 {
      for other in edges_16 {
        check_all!(u16, value, other, size);
      }
    }
  }
  let edges_32 = [0, 1, 2, 7, 12, 360, 65_535, 65_536, 2_147_483_647, 2_147_483_648, u32::MAX - 1, u32::MAX];
  for size in edges_32.into_iter().filter(|size| *size > 0) {
    for value in edges_32 {
      for other in edges_32 {
        check_all!(u32, value, other, size);
      }
    }
  }
}

#[test]
fn test_edge_cases_of_series_and_cycles() {
  // Subtracting more than the whole series, once a panic or a wrong answer
  assert_eq!(3u8.series_sub(30, 27), 27);
  assert_eq!(3u8.series_sub(100, 27), 11);
  assert_eq!(3u8.cycle_sub(200, 24), 19);
  // A receiver of 0 is the place before 1
  assert_eq!(0u8.series_add(0, 27), 27);
  assert_eq!(0u8.series_add(1, 27), 1);
  assert_eq!(0u8.series_sub(1, 27), 26);
  // A receiver at or beyond the end of the cycle is reduced to it first
  assert_eq!(27u8.cycle_sub(0, 27), 0);
  assert_eq!(27u8.cycle_sub(27, 27), 0);
  assert_eq!(40u8.series_sub(1, 12), 3);
  // Sums beyond the type's own range
  assert_eq!(250u8.cycle_add(250, 255), 245);
  assert_eq!(u32::MAX.series_add(u32::MAX, u32::MAX), u32::MAX);
  // A series of one place
  assert_eq!(1u8.series_add(5, 1), 1);
  assert_eq!(1u8.series_sub(5, 1), 1);
}

#[test]
fn test_edge_cases() {
  let add_result_1 = 0u8.series_add(0, 27);
  assert_eq!(add_result_1, 27);
  let add_result_2 = 2u8.series_add(20, 12);
  assert_eq!(add_result_2, 10);
  let sub_result_1 = 3u8.series_sub(30, 27);
  assert_eq!(sub_result_1, 27);
  let sub_result_2 = 40u8.series_sub(1, 12);
  assert_eq!(sub_result_2, 3);
}

#[test]
#[should_panic]
fn test_a_cycle_of_no_places_panics() {
  let _ = 3u8.series_add(1, 0);
}

/// The methods as they were up to version 0.2.2, to show that nothing has changed within
/// the ranges that were documented for them.
mod before {
  macro_rules! old {
    ($name:ident, $t:ty, $u:ty) => {
      pub mod $name {
        pub fn cycle_sub(value: $t, other: $t, base: $t) -> $t {
          if value < other {
            let b2 = base as $u;
            ((b2 + value as $u - other as $u) % b2) as $t
          } else {
            value - (other % base)
          }
        }

        pub fn series_add(value: $t, other: $t, limit: $t) -> $t {
          let start_val = value - 1;
          let b2 = limit as $u;
          let result: $u = start_val as $u + other as $u;
          if result < b2 { result as $t + 1 } else { (result % limit as $u) as $t + 1 }
        }

        pub fn series_sub(value: $t, other: $t, limit: $t) -> $t {
          let start_val = value - 1;
          if start_val < other {
            let b2 = limit as $u;
            ((b2 + start_val as $u - other as $u) % b2) as $t + 1
          } else {
            start_val - (other % limit) + 1
          }
        }
      }
    };
  }
  old!(small, u8, u16);
}

#[test]
fn test_documented_ranges_are_unchanged() {
  for size in 1..=u8::MAX {
    for other in 0..=u8::MAX {
      for value in 0..=u8::MAX {
        // cycle_sub was documented for a receiver within the cycle and an amount up to its size
        if value < size && other <= size {
          assert_eq!(value.cycle_sub(other, size), before::small::cycle_sub(value, other, size));
        }
        // series_add for any receiver but 0
        if value > 0 {
          assert_eq!(value.series_add(other, size), before::small::series_add(value, other, size));
        }
        // series_sub for a receiver within the series and an amount up to its size
        if value >= 1 && value <= size && other <= size {
          assert_eq!(value.series_sub(other, size), before::small::series_sub(value, other, size));
        }
      }
    }
  }
}

#[cfg(feature = "num")]
mod series_nums {
  use rotary_add::*;

  type Month = SeriesNum<12>;
  type Mansion = SeriesNum<27>;

  #[test]
  fn test_values_indexes_and_rotations() {
    let december = series_num!(12, 12);
    assert_eq!((december.value(), december.index(), december.rotations()), (12, 11, 0));
    assert_eq!((december + 1).value(), 1);
    assert_eq!((december + 1).rotations(), 1);
    // Numbers outside the cycle are places in other rounds
    assert_eq!((Month::new(13).value(), Month::new(13).rotations()), (1, 1));
    assert_eq!((Month::new(0).value(), Month::new(0).rotations()), (12, -1));
    assert_eq!((Month::new(-12).value(), Month::new(-12).rotations()), (12, -2));
    assert_eq!(Month::from_index(0), Month::new(1));
    assert_eq!(Month::default().value(), 1);
    assert_eq!((Month::SIZE, december.size()), (12, 12));
    assert_eq!(Month::new(25).raw_index(), 24);
    assert_eq!(Month::new(25).normalized(), Month::new(1));
    assert_eq!(u16::from(Month::new(14)), 2);
    assert_eq!(format!("{} of {}", Month::new(14), Month::SIZE), "2 of 12");
  }

  #[test]
  fn test_adding_and_subtracting_any_amount() {
    assert_eq!((series_num!(3, 27) - 30).value(), 27);
    assert_eq!((series_num!(3, 27) - 100).value(), 11);
    assert_eq!((series_num!(3, 27) - 100).rotations(), -4);
    assert_eq!((series_num!(3, 27) + -100).value(), 11);
    assert_eq!((series_num!(3, 27) - -100).value(), 22);
    assert_eq!((series_num!(3, 27) + 1_000_000_007).value(), ((2 + 1_000_000_007i64) % 27 + 1) as u16);
    let mut day = series_num!(6, 7);
    day += 2;
    assert_eq!(day.value(), 1);
    day -= 9;
    assert_eq!(day.value(), 6);
    // The difference of two places is a number of steps, with its sign
    assert_eq!(Mansion::new(5) - Mansion::new(2), 3);
    assert_eq!(Mansion::new(2) - Mansion::new(5), -3);
    assert_eq!(Mansion::new(2) + (Mansion::new(5) - Mansion::new(2)), Mansion::new(5));
  }

  #[test]
  fn test_equality_keeps_the_round() {
    assert_ne!(Month::new(13), Month::new(1));
    assert!(Month::new(13).same_place(Month::new(1)));
    assert!(!Month::new(13).same_place(Month::new(2)));
    assert!(Month::new(13) > Month::new(12));
  }

  #[test]
  fn test_counting_inclusively() {
    // The first from a place is the place itself
    assert_eq!(Month::new(11).nth(1), Month::new(11));
    assert_eq!(Month::new(11).nth(3).value(), 1);
    assert_eq!(Month::new(12).nth(9).value(), 8);
    assert_eq!(Month::new(1).nth(0).value(), 12);
    assert_eq!(Month::new(1).nth(-1).value(), 11);
    assert_eq!(Month::new(11).count_to(Month::new(11)), 1);
    assert_eq!(Month::new(11).count_to(Month::new(1)), 3);
    assert_eq!(Month::new(1).count_to(Month::new(12)), 12);
    assert_eq!(Month::new(2).count_to(Month::new(1)), 12);
    assert_eq!(Mansion::new(26).count_to(Mansion::new(2 + 27 * 5)), 4);
    for from in 1..=27 {
      for n in -60..=60 {
        let place = Mansion::new(from);
        if n >= 1 {
          assert_eq!(place.count_to(place.nth(n)) as i64, (n - 1) % 27 + 1);
        }
        assert_eq!(place.nth(n), place + (n - 1));
      }
    }
  }

  #[test]
  fn test_moving_to_another_cycle() {
    // 27 places shared among 9 in turn
    for number in 1..=27i64 {
      let shared: SeriesNum<9> = Mansion::new(number).in_cycle_of();
      assert_eq!(shared.value() as i64, (number - 1) % 9 + 1);
      assert_eq!(shared.rotations(), (number - 1) / 9);
    }
    assert_eq!(Mansion::new(10).in_cycle_of::<9>().value(), 1);
  }

  #[test]
  fn test_the_macro_takes_any_integer_and_a_constant_size() {
    const SIGNS: u8 = 12;
    let (small, large, negative): (u8, u32, i16) = (11, 23, -1);
    assert_eq!(series_num!(small, SIGNS).value(), 11);
    assert_eq!(series_num!(large, SIGNS).value(), 11);
    assert_eq!(series_num!(negative, SIGNS).value(), 11);
    assert_eq!(series_num!(small + 2, SIGNS).value(), 1);
    assert_eq!(series_num!(5, 6 + 6), SeriesNum::<12>::new(5));
    assert_eq!(series_num!(300, 255).value(), 45);
    // The size may be a constant of another integer type
    const DAYS: u32 = 365;
    assert_eq!(series_num!(366, DAYS).value(), 1);
    assert_eq!(series_num!(7, 1).value(), 1);
  }

  #[test]
  fn test_cycles_longer_than_255() {
    type DayOfYear = SeriesNum<365>;
    type Degree = SeriesNum<360>;
    assert_eq!((DayOfYear::new(360) + 10).value(), 5);
    assert_eq!((DayOfYear::new(1) - 1).value(), 365);
    assert_eq!(DayOfYear::new(300).index(), 299);
    assert_eq!(Degree::new(350).nth(21).value(), 10);
    assert_eq!(Degree::new(350).count_to(Degree::new(10)), 21);
    assert_eq!(Degree::new(721).rotations(), 2);
    assert_eq!((DayOfYear::SIZE, Degree::SIZE), (365, 360));
    // The longest cycle there can be
    type Longest = SeriesNum<{ u16::MAX }>;
    assert_eq!((Longest::new(65_535) + 1).value(), 1);
    assert_eq!((Longest::new(1) - 1).value(), 65_535);
    // Twelve signs of thirty degrees: a degree of the circle to its sign
    for degree in 1..=360u16 {
      let place = series_num!(degree, 360);
      assert_eq!((place.value(), place.index() / 30), (degree, (degree as usize - 1) / 30));
      // The u16 series methods agree
      for other in [0u16, 1, 359, 360, 361, 40_000, u16::MAX] {
        assert_eq!((place + other as i64).value(), degree.series_add(other, 360));
        assert_eq!((place - other as i64).value(), degree.series_sub(other, 360));
      }
    }
  }

  #[test]
  fn test_the_ends_of_the_range_keep_the_place() {
    // What the place should be, worked out in numbers too wide to overflow
    fn place(index: i128, size: i128) -> u16 {
      (index.rem_euclid(size) + 1) as u16
    }
    let ends = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    for start in ends {
      for steps in ends {
        let (at_7, at_27, at_365) = (SeriesNum::<7>::from_index(start), SeriesNum::<27>::from_index(start), SeriesNum::<365>::from_index(start));
        let (sum, difference, nth) = (start as i128 + steps as i128, start as i128 - steps as i128, start as i128 + steps as i128 - 1);
        assert_eq!(((at_7 + steps).value(), (at_27 + steps).value(), (at_365 + steps).value()), (place(sum, 7), place(sum, 27), place(sum, 365)));
        assert_eq!(((at_7 - steps).value(), (at_27 - steps).value(), (at_365 - steps).value()), (place(difference, 7), place(difference, 27), place(difference, 365)));
        assert_eq!((at_27.nth(steps).value(), at_365.nth(steps).value()), (place(nth, 27), place(nth, 365)));
        let other = SeriesNum::<27>::from_index(steps);
        assert_eq!(at_27.count_to(other), place(steps as i128 - start as i128, 27));
        // The difference of two places never panics
        let _ = at_27 - other;
      }
      assert_eq!(SeriesNum::<27>::new(start).value(), place(start as i128 - 1, 27));
    }
    // Within the range the rounds are kept; past its end they start again
    let last = SeriesNum::<12>::from_index(i64::MAX);
    assert_eq!(last.rotations(), i64::MAX / 12);
    assert_eq!((last + 1).rotations(), 0);
    let mut moving = last;
    moving += 5;
    moving -= 5;
    assert!(moving.same_place(last));
  }

  #[test]
  fn test_series_nums_agree_with_the_series_methods() {
    macro_rules! agree {
      ($($size:literal),*) => {$(
        for value in 1..=$size {
          for other in 0..=u8::MAX {
            assert_eq!((series_num!(value, $size) + other as i64).value(), value.series_add(other, $size) as u16);
            assert_eq!((series_num!(value, $size) - other as i64).value(), value.series_sub(other, $size) as u16);
          }
        }
      )*};
    }
    agree!(1u8, 2u8, 7u8, 9u8, 12u8, 27u8, 28u8, 30u8, 60u8, 108u8, 255u8);
  }
  
}

#[cfg(feature = "num")]
mod cycle_nums {
  use rotary_add::*;

  type Minute = CycleNum<60>;
  type Hour = CycleNum<24>;
  type Degree = CycleNum<360>;

  #[test]
  fn test_values_and_rotations() {
    let minute = cycle_num!(50, 60);
    assert_eq!((minute.value(), minute.index(), minute.rotations()), (50, 50, 0));
    assert_eq!(((minute + 25).value(), (minute + 25).rotations()), (15, 1));
    // Numbers outside the cycle are places in other rounds
    assert_eq!((Minute::new(60).value(), Minute::new(60).rotations()), (0, 1));
    assert_eq!((Minute::new(-1).value(), Minute::new(-1).rotations()), (59, -1));
    assert_eq!((Minute::new(-60).value(), Minute::new(-60).rotations()), (0, -1));
    assert_eq!(Minute::default().value(), 0);
    assert_eq!((Minute::SIZE, minute.size()), (60, 60));
    assert_eq!(Minute::new(135).raw_index(), 135);
    assert_eq!(Minute::new(135).normalized(), Minute::new(15));
    assert_eq!(u16::from(Hour::new(27)), 3);
    assert_eq!(format!("{}:{:02}", Hour::new(27), Minute::new(65)), "3:05");
    // The first place is 0, and the last is one less than the size
    assert_eq!((Degree::new(0).value(), Degree::new(359).value(), Degree::new(360).value()), (0, 359, 0));
  }

  #[test]
  fn test_adding_and_subtracting_any_amount() {
    assert_eq!((cycle_num!(22, 24) + 6).value(), 4);
    assert_eq!((cycle_num!(3, 24) - 5).value(), 22);
    assert_eq!((cycle_num!(3, 24) - 200).value(), 19);
    assert_eq!((cycle_num!(3, 24) + -200).value(), 19);
    assert_eq!((cycle_num!(10, 360) - 20).value(), 350);
    let mut minute = cycle_num!(50, 60);
    minute += 25;
    assert_eq!(minute.value(), 15);
    minute -= 80;
    assert_eq!((minute.value(), minute.rotations()), (55, -1));
    assert_eq!(Hour::new(5) - Hour::new(2), 3);
    assert_eq!(Hour::new(2) - Hour::new(5), -3);
    assert_eq!(Hour::new(22).steps_to(Hour::new(4)), 6);
    assert_eq!(Hour::new(4).steps_to(Hour::new(4 + 24 * 3)), 0);
    assert_ne!(Hour::new(24), Hour::new(0));
    assert!(Hour::new(24).same_place(Hour::new(0)));
  }

  #[test]
  fn test_rotations_carry_into_the_next_unit() {
    // 100,000 seconds as days, hours, minutes and seconds
    let seconds = CycleNum::<60>::new(100_000);
    let minutes = CycleNum::<60>::new(seconds.rotations());
    let hours = CycleNum::<24>::new(minutes.rotations());
    assert_eq!((hours.rotations(), hours.value(), minutes.value(), seconds.value()), (1, 3, 46, 40));
    // The same position in a longer cycle: minute 135 of the hour is minute 135 of the day
    let of_day: CycleNum<1440> = Minute::new(135).in_cycle_of();
    assert_eq!((of_day.value(), of_day.rotations()), (135, 0));
  }

  #[test]
  fn test_cycle_nums_and_series_nums_are_the_same_places() {
    // Place 0 is the 1st
    assert_eq!(cycle_num!(0, 12).to_series_num(), series_num!(1, 12));
    assert_eq!(series_num!(12, 12).to_cycle_num(), cycle_num!(11, 12));
    assert_eq!(SeriesNum::<12>::from(cycle_num!(11, 12)).value(), 12);
    assert_eq!(CycleNum::<12>::from(series_num!(1, 12)).value(), 0);
    for number in -30..=30i64 {
      let cycle_num = CycleNum::<12>::new(number);
      let series_num = cycle_num.to_series_num();
      assert_eq!((series_num.value(), series_num.rotations()), (cycle_num.value() + 1, cycle_num.rotations()));
      assert_eq!((series_num.index(), series_num.to_cycle_num()), (cycle_num.index(), cycle_num));
      assert_eq!(CycleNum::from_series_num(series_num + 5), cycle_num + 5);
    }
  }

  #[test]
  fn test_the_macro_takes_any_integer_and_a_constant_size() {
    const VIGHATIS: u8 = 60;
    let (small, large, negative): (u8, u32, i16) = (59, 119, -1);
    assert_eq!(cycle_num!(small, VIGHATIS).value(), 59);
    assert_eq!(cycle_num!(large, VIGHATIS).value(), 59);
    assert_eq!(cycle_num!(negative, VIGHATIS).value(), 59);
    assert_eq!(cycle_num!(small + 1, VIGHATIS).value(), 0);
    assert_eq!(cycle_num!(5, 30 + 30), CycleNum::<60>::new(5));
    assert_eq!(cycle_num!(7, 1).value(), 0);
    assert_eq!(cycle_num!(65_535, 65_535).value(), 0);
  }

  #[test]
  fn test_cycle_nums_agree_with_the_cycle_methods() {
    for value in 0..60u8 {
      for other in 0..=u8::MAX {
        assert_eq!((cycle_num!(value, 60) + other as i64).value(), value.cycle_add(other, 60) as u16);
        assert_eq!((cycle_num!(value, 60) - other as i64).value(), value.cycle_sub(other, 60) as u16);
      }
    }
    for value in [0u16, 1, 179, 180, 359] {
      for other in [0u16, 1, 359, 360, 361, 40_000, u16::MAX] {
        assert_eq!((cycle_num!(value, 360) + other as i64).value(), value.cycle_add(other, 360));
        assert_eq!((cycle_num!(value, 360) - other as i64).value(), value.cycle_sub(other, 360));
      }
    }
  }

  #[test]
  fn test_the_ends_of_the_range_keep_the_place() {
    let ends = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    for start in ends {
      for steps in ends {
        let place = |number: i128, size: i128| number.rem_euclid(size) as u16;
        let (at_60, at_360) = (CycleNum::<60>::new(start), CycleNum::<360>::new(start));
        let (sum, difference) = (start as i128 + steps as i128, start as i128 - steps as i128);
        assert_eq!(((at_60 + steps).value(), (at_360 + steps).value()), (place(sum, 60), place(sum, 360)));
        assert_eq!(((at_60 - steps).value(), (at_360 - steps).value()), (place(difference, 60), place(difference, 360)));
        assert_eq!(at_60.steps_to(CycleNum::new(steps)), place(steps as i128 - start as i128, 60));
        let _ = at_60 - CycleNum::new(steps);
        // The series number of an extreme cycle number is still the same place
        assert_eq!(at_60.to_series_num().value(), at_60.value() + 1);
      }
    }
  }
}

#[cfg(feature = "num")]
mod places {
  use rotary_add::*;

  #[test]
  fn test_to_takes_the_number_and_as_takes_the_index() {
    // The length comes from the type the result is given, or from the call
    let month: SeriesNum<12> = 4.to_series_num();
    assert_eq!(month, SeriesNum::new(4));
    assert_eq!(4.as_series_num::<12>(), SeriesNum::from_index(4));
    assert_eq!((4.to_series_num::<12>().value(), 4.as_series_num::<12>().value()), (4, 5));
    let hour: CycleNum<24> = 3.to_cycle_num();
    assert_eq!(hour, CycleNum::new(3));
    assert_eq!(3.to_cycle_num::<12>(), CycleNum::new(3));
    // The same index is the same place either way
    assert_eq!(4.as_series_num::<12>().to_cycle_num(), 4.to_cycle_num::<12>());
    // A cycle number of a cycle of 12 runs from 0 to 11
    assert_eq!((0.to_cycle_num::<12>().value(), 11.to_cycle_num::<12>().value(), 12.to_cycle_num::<12>().value()), (0, 11, 0));
    assert_eq!((1.to_series_num::<12>().value(), 12.to_series_num::<12>().value(), 13.to_series_num::<12>().value()), (1, 12, 1));
    // Results can be used at once
    assert_eq!((11.to_series_num::<12>() + 3).value(), 2);
    assert_eq!(350u16.to_cycle_num::<360>().steps_to(10u16.to_cycle_num()), 20);
  }

  #[test]
  fn test_every_integer_type() {
    macro_rules! check {
      ($($t:ty),*) => {$(
        let n: $t = 100;
        assert_eq!(n.to_series_num::<27>(), SeriesNum::<27>::new(100), stringify!($t));
        assert_eq!(n.as_series_num::<27>(), SeriesNum::<27>::from_index(100), stringify!($t));
        assert_eq!(n.to_cycle_num::<27>(), CycleNum::<27>::new(100), stringify!($t));
        assert_eq!(n.to_cycle_num::<27>(), CycleNum::<27>::new(100), stringify!($t));
        assert_eq!(<$t>::MAX.to_cycle_num::<60>().value() as i128, (<$t>::MAX as i128).rem_euclid(60));
        assert_eq!(<$t>::MAX.to_series_num::<60>().value() as i128, (<$t>::MAX as i128 - 1).rem_euclid(60) + 1);
        assert_eq!(<$t>::MIN.to_cycle_num::<60>().value() as i128, (<$t>::MIN as i128).rem_euclid(60));
        assert_eq!(<$t>::MIN.to_series_num::<60>().value() as i128, (<$t>::MIN as i128 - 1).rem_euclid(60) + 1);
      )*};
    }
    check!(u8, u16, u32, i8, i16, i32, i64);
    // Negative numbers are places before the first round
    assert_eq!(((-1i8).to_cycle_num::<12>().value(), (-1i8).to_cycle_num::<12>().rotations()), (11, -1));
    assert_eq!((0i16.to_series_num::<12>().value(), (-1i32).as_series_num::<12>().value()), (12, 12));
  }
}
