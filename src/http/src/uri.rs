use crate::error::*;

#[derive(Debug)]
pub struct Uri<'a> {
    inner: &'a [u8],
}

impl<'a> Uri<'a> {
    pub fn from_bytes(bytes: Option<&'a [u8]>) -> Result<Self, Error> {
        let inner = match bytes {
            Some(u) => u,
            None => return Err(Error::InvalidUri),
        };

        Ok(Self {
            inner,
        })
    }

    pub fn debug(&self) {
        println!("{:?}", String::from_utf8_lossy(self.inner));
    }
}

impl std::fmt::Display for Uri<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", String::from_utf8_lossy(self.inner))
    }
}
