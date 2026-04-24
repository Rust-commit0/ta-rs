use crate::errors::*;
use crate::traits::{Close, High, Low, Open, Volume};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
/// Data item is used as an input for indicators.
///
/// # Example
///
/// ```
/// use ta::DataItem;
/// use ta::{Open, High, Low, Close, Volume};
///
/// let item = DataItem::builder()
///     .open(20.0)
///     .high(25.0)
///     .low(15.0)
///     .close(21.0)
///     .volume(7500.0)
///     .build()
///     .unwrap();
///
/// assert_eq!(item.open(), 20.0);
/// assert_eq!(item.high(), 25.0);
/// assert_eq!(item.low(), 15.0);
/// assert_eq!(item.close(), 21.0);
/// assert_eq!(item.volume(), 7500.0);
/// ```
///
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct DataItem {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
}
impl DataItem {
    pub fn builder() -> DataItemBuilder {
        panic!("STUB: not implemented");
    }
}
impl Open for DataItem {
    fn open(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl High for DataItem {
    fn high(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Low for DataItem {
    fn low(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Close for DataItem {
    fn close(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Volume for DataItem {
    fn volume(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
pub struct DataItemBuilder {
    open: Option<f64>,
    high: Option<f64>,
    low: Option<f64>,
    close: Option<f64>,
    volume: Option<f64>,
}
impl DataItemBuilder {
    pub fn new() -> Self {
        panic!("STUB: not implemented");
    }
    pub fn open(mut self, val: f64) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn high(mut self, val: f64) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn low(mut self, val: f64) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn close(mut self, val: f64) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn volume(mut self, val: f64) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn build(self) -> Result<DataItem> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_builder() {
        fn assert_valid((open, high, low, close, volume): (f64, f64, f64, f64, f64)) {
            let result = DataItem::builder()
                .open(open)
                .high(high)
                .low(low)
                .close(close)
                .volume(volume)
                .build();
            assert!(result.is_ok());
        }
        fn assert_invalid(record: (f64, f64, f64, f64, f64)) {
            let (open, high, low, close, volume) = record;
            let result = DataItem::builder()
                .open(open)
                .high(high)
                .low(low)
                .close(close)
                .volume(volume)
                .build();
            assert_eq!(result, Err(TaError::DataItemInvalid));
        }
        let valid_records = vec![
            (20.0, 25.0, 15.0, 21.0, 7500.0), (10.0, 10.0, 10.0, 10.0, 10.0), (0.0, 0.0,
            0.0, 0.0, 0.0),
        ];
        for record in valid_records {
            assert_valid(record)
        }
        let invalid_records = vec![
            (- 1.0, 25.0, 15.0, 21.0, 7500.0), (20.0, - 1.0, 15.0, 21.0, 7500.0), (20.0,
            25.0, 15.0, - 1.0, 7500.0), (20.0, 25.0, 15.0, 21.0, - 1.0), (14.9, 25.0,
            15.0, 21.0, 7500.0), (25.1, 25.0, 15.0, 21.0, 7500.0), (20.0, 25.0, 15.0,
            14.9, 7500.0), (20.0, 25.0, 15.0, 25.1, 7500.0), (20.0, 15.0, 25.0, 21.0,
            7500.0),
        ];
        for record in invalid_records {
            assert_invalid(record)
        }
    }
}
