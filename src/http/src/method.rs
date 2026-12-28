use crate::error::*;

#[derive(Debug)]
pub struct Method {
    inner: Inner,
}

impl Method {
    pub fn from_bytes(bytes: Option<&[u8]>) -> Result<Self, Error> {
        let inner = match bytes {
            Some(b"GET") => Inner::Get,
            Some(b"POST") => Inner::Post,
            _ => return Err(Error::InvalidMethod)
        };

        Ok(Self {
            inner,
        })
    }
}

#[derive(Debug)]
enum Inner {
    Get,
    Post,
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.inner {
            Inner::Get => write!(f, "GET"),
            Inner::Post => write!(f, "POST"),
        }
    }
}
