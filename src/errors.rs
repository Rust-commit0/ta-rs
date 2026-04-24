use std::error::Error;
use std::fmt::{Display, Formatter};
pub type Result<T> = std::result::Result<T, TaError>;
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum TaError {
    InvalidParameter,
    DataItemIncomplete,
    DataItemInvalid,
}
impl Display for TaError {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        panic!("STUB: not implemented");
    }
}
impl Error for TaError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        panic!("STUB: not implemented");
    }
}
