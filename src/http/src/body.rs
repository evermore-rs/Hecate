use crate::error::Error;

pub struct Body<'a> {
    body: &'a [u8],
}

impl<'a> Body<'a> {
    pub fn from_bytes(bytes: &'a [u8]) -> Self {
        Self {
            body: bytes,
        }
    }
}

impl std::fmt::Display for Body<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", String::from_utf8_lossy(self.body))
    }
}
