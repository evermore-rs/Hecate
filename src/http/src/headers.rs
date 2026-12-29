use crate::error::*;

#[derive(Debug)]
pub struct Headers<'a> {
    pub headers: Vec<Header<'a>>,
}

impl<'a> Headers<'a> {
    pub fn from_bytes(headers_list: Vec<&'a[u8]>) -> Result<Self, Error> {
        let mut headers = Vec::new();

        for h in headers_list {
            match Header::from_bytes(h) {
                Some(header) => headers.push(header),
                None => return Err(Error::InvalidHeader),
            };
        }

        Ok(Self {
            headers,
        })
    }
}

#[derive(Debug)]
pub struct Header<'a> {
    name: &'a [u8],
    value: &'a [u8],
}

impl<'a> Header<'a> {
    pub fn from_bytes(header: &'a[u8]) -> Option<Self> {
        let mut split = header.splitn(2, |&b| b == b':');

        let name = split.next()?;
        let value = split.next()?.trim_ascii_start();

        Some(Self {
            name,
            value,
        })
    }
}

impl std::fmt::Display for Header<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}",
            String::from_utf8_lossy(self.name),
            String::from_utf8_lossy(self.value),
        )
    }
}

impl std::fmt::Display for Headers<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for header in &self.headers {
            write!(f, "{}", header)?;
        }

        Ok(())
    }
}
