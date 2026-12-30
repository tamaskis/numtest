#[allow(unused_imports)]
use crate::compare::Compare;

/// Asserts exact equality between two floating-point numbers.
///
/// # Arguments
///
/// * `a` - The first floating-point number to compare.
/// * `b` - The second floating-point number to compare against.
///
/// # Panics
///
/// If the two floating-point numbers are not exactly equal.
///
/// # Note
///
/// See [`Compare::is_equal_numtest`] for details on how exact equality is defined.
///
/// # Examples
///
/// ```
/// use numtest::assert_equal;
///
/// assert_equal!(2.0, 2.0)
/// ```
///
/// ```
/// use numtest::assert_equal;
///
/// assert_equal!(f64::NAN, f64::NAN)
/// ```
///
/// ```should_panic
/// use numtest::assert_equal;
///
/// assert_equal!(2.0, 2.01)
/// ```
#[macro_export]
macro_rules! assert_equal {
    ($a:expr, $b:expr) => {{
        #[allow(unused_imports)]
        use $crate::Compare as _;
        let are_equal = ($a).is_equal_numtest($b);
        if !are_equal {
            panic!(
                "\nValues are not exactly equal.\n --> a: {:?}\n --> b: {:?}\n",
                $a, $b
            );
        }
    }};
}

/// Asserts equality of two floating-point numbers to within a specified decimal precision.
///
/// # Arguments
///
/// * `a` - The first floating-point number to compare.
/// * `b` - The second floating-point number to compare against.
/// * `decimal` - Decimal precision to use for comparison.
///
/// # Panics
///
/// If the two floating-point numbers are not equal to within the specified decimal precision.
///
/// # Note
///
/// See [`Compare::is_equal_to_decimal_numtest`] for details on how equality to within a specified decimal
/// precision is defined.
///
/// # Examples
///
/// ```
/// use numtest::assert_equal_to_decimal;
///
/// assert_equal_to_decimal!(2.0, 2.012, 2)
/// ```
///
/// ```should_panic
/// use numtest::assert_equal_to_decimal;
///
/// assert_equal_to_decimal!(2.0, 2.012, 4)
/// ```
#[macro_export]
macro_rules! assert_equal_to_decimal {
    ($a:expr, $b:expr, $decimal:expr) => {{
        #[allow(unused_imports)]
        use $crate::Compare as _;
        let (are_equal, actual_decimal) = $a.is_equal_to_decimal_numtest($b, $decimal);
        if !are_equal {
            panic!(
                "\nValues are not equal to {} decimal places. They ARE equal to {} decimal places.\
                \n --> a: {:?}\n --> b: {:?}\n",
                $decimal, actual_decimal, $a, $b
            );
        }
    }};
}

/// Asserts equality of two floating-point numbers to within a specified absolute tolerance.
///
/// # Arguments
///
/// * `a` - The first floating-point number to compare.
/// * `b` - The second floating-point number to compare against.
/// * `atol` - Absolute tolerance.
///
/// # Panics
///
/// If the two floating-point numbers are not equal to within the specified absolute tolerance.
///
/// # Note
///
/// See [`Compare::is_equal_to_atol_numtest`] for details on how equality to within a specified absolute
/// tolerance is defined.
///
/// # Examples
///
/// ```
/// use numtest::assert_equal_to_atol;
///
/// assert_equal_to_atol!(2.0, 2.00001, 1e-3);
/// ```
///
/// ```should_panic
/// use numtest::assert_equal_to_atol;
///
/// assert_equal_to_atol!(2.0, 2.00001, 1e-6);
/// ```
#[macro_export]
macro_rules! assert_equal_to_atol {
    ($a:expr, $b:expr, $atol:expr) => {{
        #[allow(unused_imports)]
        use $crate::Compare as _;
        let (are_equal, abs_diff) = $a.is_equal_to_atol_numtest($b, $atol);
        if !are_equal {
            panic!(
                "\nValues are not equal to within an absolute tolerance of {}. They ARE equal to \
                within an absolute tolerance of {}.\n --> a: {:?}\n --> b: {:?}\n",
                $atol, abs_diff, $a, $b
            );
        }
    }};
}

/// Asserts equality of two floating-point numbers to within a specified relative tolerance.
///
/// # Arguments
///
/// * `a` - The first floating-point number to compare.
/// * `b` - The second floating-point number to compare against.
/// * `rtol` - Relative tolerance.
///
/// # Panics
///
/// If the two floating-point numbers are not equal to within the specified relative tolerance.
///
/// # Note
///
/// See [`Compare::is_equal_to_rtol_numtest`] for details on how equality to within a specified relative
/// tolerance is defined.
///
/// # Examples
///
/// ```
/// use numtest::assert_equal_to_rtol;
///
/// assert_equal_to_rtol!(2.0, 2.01, 0.05);
/// ```
///
/// ```should_panic
/// use numtest::assert_equal_to_rtol;
///
/// assert_equal_to_rtol!(2.0, 2.01, 1e-5);
/// ```
#[macro_export]
macro_rules! assert_equal_to_rtol {
    ($a:expr, $b:expr, $rtol:expr) => {{
        #[allow(unused_imports)]
        use $crate::Compare as _;
        let (are_equal, rel_diff) = $a.is_equal_to_rtol_numtest($b, $rtol);
        if !are_equal {
            panic!(
                "\nValues are not equal to within a relative tolerance of {}. They ARE equal to \
                within a relative tolerance of {}.\n --> a: {:?}\n --> b: {:?}\n",
                $rtol, rel_diff, $a, $b
            );
        }
    }};
}

#[cfg(test)]
#[allow(clippy::unreadable_literal)]
mod tests {
    use super::Compare;

    #[test]
    fn assert_equal_should_pass() {
        assert_equal!(0.0_f32, 0.0_f32);
        assert_equal!(1.0_f32, 1.0_f32);
        assert_equal!(1.1234_f32, 1.1234_f32);
        assert_equal!(-1.0_f32, -1.0_f32);
        assert_equal!(f32::NAN, f32::NAN);
        assert_equal!(-f32::NAN, f32::NAN);
        assert_equal!(-f32::NAN, -f32::NAN);
        assert_equal!(f32::INFINITY, f32::INFINITY);
        assert_equal!(f32::NEG_INFINITY, f32::NEG_INFINITY);
        assert_equal!(-f32::INFINITY, f32::NEG_INFINITY);
    }

    #[test]
    #[should_panic(expected = "\nValues are not exactly equal.\n --> a: 0.0\n --> b: 1.0\n")]
    fn assert_equal_should_fail_1() {
        assert_equal!(0.0, 1.0);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not exactly equal.\n --> a: 1.234567\n --> b: 1.234568\n"
    )]
    fn assert_equal_should_fail_2() {
        assert_equal!(1.234567, 1.234568);
    }

    #[test]
    #[should_panic(expected = "\nValues are not exactly equal.\n --> a: NaN\n --> b: 0.0\n")]
    fn assert_equal_should_fail_3() {
        assert_equal!(f64::NAN, 0.0);
    }

    #[test]
    #[should_panic(expected = "\nValues are not exactly equal.\n --> a: NaN\n --> b: inf\n")]
    fn assert_equal_should_fail_4() {
        assert_equal!(f64::NAN, f64::INFINITY);
    }

    #[test]
    fn assert_equal_to_decimal_should_pass() {
        assert_equal_to_decimal!(1.0_f32, 0.9999999, 6);
        assert_equal_to_decimal!(1.0_f64, 1.00000001, 8);
        assert_equal_to_decimal!(1234.2222_f64, 1234.2223_f64, 3);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to 8 decimal places. They ARE equal to 7 decimal places.\n --> a: 1.0\n --> b: 0.9999999\n"
    )]
    fn assert_equal_to_decimal_should_fail_1() {
        assert_equal_to_decimal!(1.0_f32, 0.9999999, 8);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to 10 decimal places. They ARE equal to 8 decimal places.\n --> a: 1.0\n --> b: 1.00000001\n"
    )]
    fn assert_equal_to_decimal_should_fail_2() {
        assert_equal_to_decimal!(1.0_f64, 1.00000001, 10);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to 10 decimal places. They ARE equal to 4 decimal places.\n --> a: 1234.2222\n --> b: 1234.2223\n"
    )]
    fn assert_equal_to_decimal_should_fail_3() {
        assert_equal_to_decimal!(1234.2222_f64, 1234.2223_f64, 10);
    }

    #[test]
    fn assert_equal_to_atol_should_pass() {
        assert_equal_to_atol!(1.0_f32, 0.9999999, 1e-5);
        assert_equal_to_atol!(1.0_f64, 1.00000001, 1e-5);
        assert_equal_to_atol!(1234.2222_f64, 1234.2223_f64, 0.1);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to within an absolute tolerance of 0.00000001. They ARE equal to within an absolute tolerance of 0.00000011920929.\n --> a: 1.0\n --> b: 0.9999999\n"
    )]
    fn assert_equal_to_atol_should_fail_1() {
        assert_equal_to_atol!(1.0_f32, 0.9999999, 1e-8);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to within an absolute tolerance of 0.0000000001. They ARE equal to within an absolute tolerance of 0.00000000999999993922529.\n --> a: 1.0\n --> b: 1.00000001\n"
    )]
    fn assert_equal_to_atol_should_fail_2() {
        assert_equal_to_atol!(1.0_f64, 1.00000001, 1e-10);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to within an absolute tolerance of 0.00001. They ARE equal to within an absolute tolerance of 0.00009999999997489795.\n --> a: 1234.2222\n --> b: 1234.2223\n"
    )]
    fn assert_equal_to_atol_should_fail_3() {
        assert_equal_to_atol!(1234.2222_f64, 1234.2223_f64, 1e-5);
    }

    #[test]
    fn assert_equal_to_rtol_should_pass() {
        assert_equal_to_rtol!(1.0_f32, 0.9999999, 1e-5);
        assert_equal_to_rtol!(1.0_f64, 1.00000001, 1e-5);
        assert_equal_to_rtol!(1234.2222_f64, 1234.2223_f64, 1e-5);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to within a relative tolerance of 0.000000000000001. They ARE equal to within a relative tolerance of 0.00000011920929.\n --> a: 1.0\n --> b: 0.9999999\n"
    )]
    fn assert_equal_to_rtol_should_fail_1() {
        assert_equal_to_rtol!(1.0_f32, 0.9999999, 1e-15);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to within a relative tolerance of 0.000000000000001. They ARE equal to within a relative tolerance of 0.000000009999999839225292.\n --> a: 1.0\n --> b: 1.00000001\n"
    )]
    fn assert_equal_to_rtol_should_fail_2() {
        assert_equal_to_rtol!(1.0_f64, 1.00000001, 1e-15);
    }

    #[test]
    #[should_panic(
        expected = "\nValues are not equal to within a relative tolerance of 0.000000000000001. They ARE equal to within a relative tolerance of 0.0000000810226812259817.\n --> a: 1234.2222\n --> b: 1234.2223\n"
    )]
    fn assert_equal_to_rtol_should_fail_3() {
        assert_equal_to_rtol!(1234.2222_f64, 1234.2223_f64, 1e-15);
    }

    #[test]
    fn reference_as_first_argument() {
        let a = &2.0_f64;
        assert_equal!(a, 2.0);
        assert_equal_to_decimal!(a, 2.01, 1);
        assert_equal_to_atol!(a, 2.01, 0.1);
        assert_equal_to_rtol!(a, 2.01, 0.1);
    }

    #[test]
    fn generic_over_compare() {
        fn check<T: Compare>(a: T, b: T) {
            assert_equal!(a, b);
        }
        check(1.0_f32, 1.0_f32);
        check(f64::NAN, f64::NAN);
    }
}
