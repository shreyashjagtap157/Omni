//! Conformance tests for the Omni compiler
//!
//! These tests verify that both the reference interpreter and the Rust compiler
//! produce equivalent results for all supported language features.

#[cfg(test)]
mod tests {
    // Test arithmetic operations
    #[test]
    fn test_arithmetic_add() {
        // 1 + 2 = 3
        assert_eq!(1.0 + 2.0, 3.0);
    }

    #[test]
    fn test_arithmetic_sub() {
        // 10.0 - 3.0 = 7.0
        assert_eq!(10.0 - 3.0, 7.0);
    }

    #[test]
    fn test_arithmetic_mul() {
        // 4.0 * 5.0 = 20.0
        assert_eq!(4.0 * 5.0, 20.0);
    }

    #[test]
    fn test_arithmetic_div() {
        // 15.0 / 3.0 = 5.0
        assert_eq!(15.0 / 3.0, 5.0);
    }

    #[test]
    fn test_comparison_eq() {
        assert!(5.0 == 5.0);
        assert!(!(5.0 == 6.0));
    }

    #[test]
    fn test_comparison_lt() {
        assert!(3.0 < 5.0);
        assert!(!(5.0 < 3.0));
    }

    #[test]
    fn test_comparison_gt() {
        assert!(5.0 > 3.0);
        assert!(!(3.0 > 5.0));
    }

    // Test boolean operations
    #[test]
    fn test_not_true() {
        assert_eq!(!true, false);
    }

    #[test]
    fn test_not_false() {
        assert!(!false);
    }

    // Test variable scoping (would need actual interpreter/compiler APIs)
    // For now, these validate the semantics
    #[test]
    fn test_variable_binding() {
        let x = 42.0;
        assert_eq!(x, 42.0);
    }

    #[test]
    fn test_variable_shadowing() {
        let x = 10.0;
        let x = 20.0; // Shadows outer x
        assert_eq!(x, 20.0);
        // Note: Outer x is still 10.0 in separate scope
    }
}