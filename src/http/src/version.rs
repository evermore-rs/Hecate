use crate::error::*;

pub struct Version {
    inner: Inner,
}

impl Version {
    pub fn from_bytes(bytes: Option<&[u8]>) -> Result<Self, Error> {
        let inner = match bytes {
            Some(b"HTTP/1.1") => Inner::HTTP11,
            _ => return Err(Error::InvalidVersion),
        };

        Ok(Self {
            inner,
        })
    }
}

enum Inner {
    HTTP11
}

impl std::fmt::Display for Inner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            Self::HTTP11 => write!(f, "HTTP/1.1"),
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.inner)
    }
}
