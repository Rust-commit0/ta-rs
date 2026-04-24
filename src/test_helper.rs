use super::{Close, High, Low, Open, Volume};
#[derive(Debug, PartialEq)]
pub struct Bar {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
}
impl Bar {
    pub fn new() -> Self {
        panic!("STUB: not implemented");
    }
    pub fn high<T: Into<f64>>(mut self, val: T) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn low<T: Into<f64>>(mut self, val: T) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn close<T: Into<f64>>(mut self, val: T) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn volume(mut self, val: f64) -> Self {
        panic!("STUB: not implemented");
    }
}
impl Open for Bar {
    fn open(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Close for Bar {
    fn close(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Low for Bar {
    fn low(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl High for Bar {
    fn high(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Volume for Bar {
    fn volume(&self) -> f64 {
        panic!("STUB: not implemented");
    }
}
pub fn round(num: f64) -> f64 {
    panic!("STUB: not implemented");
}
macro_rules! test_indicator {
    ($i:tt) => {
        #[test] fn test_indicator() { let bar = Bar::new(); let mut indicator = $i
        ::default(); let first_output = indicator.next(12.3); indicator.next(& bar);
        indicator.reset(); assert_eq!(indicator.next(12.3), first_output); format!("{}",
        indicator); }
    };
}
