use std::fmt;
use crate::errors::{Result, TaError};
use crate::{Low, Next, Period, Reset};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
/// Returns the lowest value in a given time frame.
///
/// # Parameters
///
/// * _period_ - size of the time frame (integer greater than 0). Default value is 14.
///
/// # Example
///
/// ```
/// use ta::indicators::Minimum;
/// use ta::Next;
///
/// let mut min = Minimum::new(3).unwrap();
/// assert_eq!(min.next(10.0), 10.0);
/// assert_eq!(min.next(11.0), 10.0);
/// assert_eq!(min.next(12.0), 10.0);
/// assert_eq!(min.next(13.0), 11.0);
/// ```
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct Minimum {
    period: usize,
    min_index: usize,
    cur_index: usize,
    deque: Box<[f64]>,
}
impl Minimum {
    pub fn new(period: usize) -> Result<Self> {
        panic!("STUB: not implemented");
    }
    fn find_min_index(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl Period for Minimum {
    fn period(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl Next<f64> for Minimum {
    type Output = f64;
    fn next(&mut self, input: f64) -> Self::Output {
        panic!("STUB: not implemented");
    }
}
impl<T: Low> Next<&T> for Minimum {
    type Output = f64;
    fn next(&mut self, input: &T) -> Self::Output {
        panic!("STUB: not implemented");
    }
}
impl Reset for Minimum {
    fn reset(&mut self) {
        panic!("STUB: not implemented");
    }
}
impl Default for Minimum {
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
impl fmt::Display for Minimum {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helper::*;
    test_indicator!(Minimum);
    #[test]
    fn test_new() {
        assert!(Minimum::new(0).is_err());
        assert!(Minimum::new(1).is_ok());
    }
    #[test]
    fn test_next() {
        let mut min = Minimum::new(3).unwrap();
        assert_eq!(min.next(4.0), 4.0);
        assert_eq!(min.next(1.2), 1.2);
        assert_eq!(min.next(5.0), 1.2);
        assert_eq!(min.next(3.0), 1.2);
        assert_eq!(min.next(4.0), 3.0);
        assert_eq!(min.next(6.0), 3.0);
        assert_eq!(min.next(7.0), 4.0);
        assert_eq!(min.next(8.0), 6.0);
        assert_eq!(min.next(- 9.0), - 9.0);
        assert_eq!(min.next(0.0), - 9.0);
    }
    #[test]
    fn test_next_with_bars() {
        fn bar(low: f64) -> Bar {
            Bar::new().low(low)
        }
        let mut min = Minimum::new(3).unwrap();
        assert_eq!(min.next(& bar(4.0)), 4.0);
        assert_eq!(min.next(& bar(4.0)), 4.0);
        assert_eq!(min.next(& bar(1.2)), 1.2);
        assert_eq!(min.next(& bar(5.0)), 1.2);
    }
    #[test]
    fn test_reset() {
        let mut min = Minimum::new(10).unwrap();
        assert_eq!(min.next(5.0), 5.0);
        assert_eq!(min.next(7.0), 5.0);
        min.reset();
        assert_eq!(min.next(8.0), 8.0);
    }
    #[test]
    fn test_default() {
        Minimum::default();
    }
    #[test]
    fn test_display() {
        let indicator = Minimum::new(10).unwrap();
        assert_eq!(format!("{}", indicator), "MIN(10)");
    }
}
