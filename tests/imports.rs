//! Tests that the assertion macros resolve everything they need on their own, regardless of how a
//! downstream crate imports them.

/// Nothing is imported; macros are invoked by path.
mod no_imports {
    #[test]
    fn float_macros() {
        numtest::assert_equal!(1.0, 1.0);
        numtest::assert_equal_to_decimal!(1.0, 1.01, 1);
        numtest::assert_equal_to_atol!(1.0, 1.01, 0.1);
        numtest::assert_equal_to_rtol!(1.0, 1.01, 0.1);
    }

    #[test]
    fn array_macros() {
        let a = [1.0, 2.0];
        let b = [1.01, 2.01];
        numtest::assert_arrays_equal!(&a, &a);
        numtest::assert_arrays_equal_to_decimal!(&a, &b, 1);
        numtest::assert_arrays_equal_to_atol!(&a, &b, 0.1);
        numtest::assert_arrays_equal_to_rtol!(&a, &b, 0.1);
    }
}

/// Only the macros are imported, without the `Compare` trait or the helper macros.
mod macros_only {
    use numtest::{assert_arrays_equal, assert_equal};

    #[test]
    fn float_macro() {
        assert_equal!(1.0, 1.0);
    }

    #[test]
    fn array_macro() {
        assert_arrays_equal!([1.0, 2.0], [1.0, 2.0]);
    }
}

/// Everything is imported, so the `Compare` trait is in scope twice inside the macros.
mod glob_import {
    use numtest::*;

    #[test]
    fn macros_and_trait() {
        assert_equal!(1.0, 1.0);
        assert_arrays_equal!([1.0, 2.0], [1.0, 2.0]);
        assert!(1.0_f64.is_equal_numtest(1.0));
    }
}
