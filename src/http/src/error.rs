#[derive(Debug)]
pub enum Error {
    InvalidHeader,
    InvalidMethod,
    InvalidUri,
    InvalidVersion,
    Empty,
    Error,
}
