use std::fmt;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use crate::errors::{Result, TaError};
use crate::{Close, Next, Period, Reset};
/// Mean Absolute Deviation (MAD)
///
/// The mean absolute deviation of a data set is the average of the absolute deviations from a
/// central point. It is a summary statistic of statistical dispersion or variability.
/// In the general form, the central point can be a mean, median, mode, or the result of any other
/// measure of central tendency or any random data point related to the given data set.
/// The absolute values of the differences between the data points and their central tendency are
/// totaled and divided by the number of data points.
///
/// # Formula
///
/// MAD(_period_) = { x<sub>1</sub> - ABS(AVG(_period_)), ..., x<sub>_period_</sub> - ABS(AVG(_period_)) } / _period_
///
/// # Parameters
///
/// * _period_ - number of periods (integer greater than 0). Default is 9.
///
/// # Links
///
/// * [Mean Absolute Deviation, Wikipedia](https://en.wikipedia.org/wiki/Mean_absolute_deviation)
///
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct MeanAbsoluteDeviation {
    period: usize,
    index: usize,
    count: usize,
    sum: f64,
    deque: Box<[f64]>,
}
impl MeanAbsoluteDeviation {
    pub fn new(period: usize) -> Result<Self> {
        panic!("STUB: not implemented");
    }
}
impl Period for MeanAbsoluteDeviation {
    fn period(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl Next<f64> for MeanAbsoluteDeviation {
    type Output = f64;
    fn next(&mut self, input: f64) -> Self::Output {
        panic!("STUB: not implemented");
    }
}
impl<T: Close> Next<&T> for MeanAbsoluteDeviation {
    type Output = f64;
    fn next(&mut self, input: &T) -> Self::Output {
        panic!("STUB: not implemented");
    }
}
impl Reset for MeanAbsoluteDeviation {
    fn reset(&mut self) {
        panic!("STUB: not implemented");
    }
}
impl Default for MeanAbsoluteDeviation {
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
impl fmt::Display for MeanAbsoluteDeviation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helper::*;
    test_indicator!(MeanAbsoluteDeviation);
    #[test]
    fn test_new() {
        assert!(MeanAbsoluteDeviation::new(0).is_err());
        assert!(MeanAbsoluteDeviation::new(1).is_ok());
    }
    #[test]
    fn test_next() {
        let mut mad = MeanAbsoluteDeviation::new(5).unwrap();
        assert_eq!(round(mad.next(1.5)), 0.0);
        assert_eq!(round(mad.next(4.0)), 1.25);
        assert_eq!(round(mad.next(8.0)), 2.333);
        assert_eq!(round(mad.next(4.0)), 1.813);
        assert_eq!(round(mad.next(4.0)), 1.48);
        assert_eq!(round(mad.next(1.5)), 1.48);
    }
    #[test]
    fn test_reset() {
        let mut mad = MeanAbsoluteDeviation::new(5).unwrap();
        assert_eq!(round(mad.next(1.5)), 0.0);
        assert_eq!(round(mad.next(4.0)), 1.25);
        mad.reset();
        assert_eq!(round(mad.next(1.5)), 0.0);
        assert_eq!(round(mad.next(4.0)), 1.25);
    }
    #[test]
    fn test_default() {
        MeanAbsoluteDeviation::default();
    }
    #[test]
    fn test_display() {
        let indicator = MeanAbsoluteDeviation::new(10).unwrap();
        assert_eq!(format!("{}", indicator), "MAD(10)");
    }
}
