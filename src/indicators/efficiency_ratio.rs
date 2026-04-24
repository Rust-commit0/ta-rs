use std::fmt;
use crate::errors::{Result, TaError};
use crate::traits::{Close, Next, Period, Reset};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
/// Kaufman's Efficiency Ratio (ER).
///
/// It is calculated by dividing the price change over a period by the absolute sum of the price movements that occurred to achieve that change.
/// The resulting ratio ranges between 0.0 and 1.0 with higher values representing a more efficient or trending market.
///
/// # Parameters
///
/// * _period_ - number of periods (integer greater than 0)
///
/// # Example
///
/// ```
/// use ta::indicators::EfficiencyRatio;
/// use ta::Next;
///
/// let mut er = EfficiencyRatio::new(4).unwrap();
/// assert_eq!(er.next(10.0), 1.0);
/// assert_eq!(er.next(13.0), 1.0);
/// assert_eq!(er.next(12.0), 0.5);
/// assert_eq!(er.next(13.0), 0.6);
/// assert_eq!(er.next(18.0), 0.8);
/// assert_eq!(er.next(19.0), 0.75);
/// ```
#[doc(alias = "ER")]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct EfficiencyRatio {
    period: usize,
    index: usize,
    count: usize,
    deque: Box<[f64]>,
}
impl EfficiencyRatio {
    pub fn new(period: usize) -> Result<Self> {
        panic!("STUB: not implemented");
    }
}
impl Period for EfficiencyRatio {
    fn period(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl Next<f64> for EfficiencyRatio {
    type Output = f64;
    fn next(&mut self, input: f64) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl<T: Close> Next<&T> for EfficiencyRatio {
    type Output = f64;
    fn next(&mut self, input: &T) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Reset for EfficiencyRatio {
    fn reset(&mut self) {
        panic!("STUB: not implemented");
    }
}
impl Default for EfficiencyRatio {
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
impl fmt::Display for EfficiencyRatio {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helper::*;
    test_indicator!(EfficiencyRatio);
    #[test]
    fn test_new() {
        assert!(EfficiencyRatio::new(0).is_err());
        assert!(EfficiencyRatio::new(1).is_ok());
    }
    #[test]
    fn test_next() {
        let mut er = EfficiencyRatio::new(3).unwrap();
        assert_eq!(round(er.next(3.0)), 1.0);
        assert_eq!(round(er.next(5.0)), 1.0);
        assert_eq!(round(er.next(2.0)), 0.2);
        assert_eq!(round(er.next(3.0)), 0.0);
        assert_eq!(round(er.next(1.0)), 0.667);
        assert_eq!(round(er.next(3.0)), 0.2);
        assert_eq!(round(er.next(4.0)), 0.2);
        assert_eq!(round(er.next(6.0)), 1.0);
    }
    #[test]
    fn test_reset() {
        let mut er = EfficiencyRatio::new(3).unwrap();
        er.next(3.0);
        er.next(5.0);
        er.reset();
        assert_eq!(round(er.next(3.0)), 1.0);
        assert_eq!(round(er.next(5.0)), 1.0);
        assert_eq!(round(er.next(2.0)), 0.2);
        assert_eq!(round(er.next(3.0)), 0.0);
    }
    #[test]
    fn test_display() {
        let er = EfficiencyRatio::new(17).unwrap();
        assert_eq!(format!("{}", er), "ER(17)");
    }
}
