use crate::{headers::Headers, method::Method, uri::Uri, version::Version, body::Body, error::Error};

pub struct Request<'a> {
    method: Method,
    uri: Uri<'a>,
    version: Version,
    pub headers: Headers<'a>,
    body: Body<'a>,
}

const CRLF: &[u8] = b"\r\n";

impl<'a> Request<'a> {
    pub fn from(
        method: Method,
        uri: Uri<'a>,
        version: Version,
        headers: Headers<'a>,
        body: Body<'a>,
    ) ->Self {
        Self {
            method,
            uri,
            version,
            headers,
            body,
        }
    }

    pub fn parse_request(message: &'a [u8]) -> Result<Self, Error> {
        println!("{}", String::from_utf8_lossy(message));

        if message.is_empty() {
            panic!("Message is empty");
        }

        let first_line_last_index = Self::pos(message, CRLF).unwrap();
        let mut current_index = first_line_last_index;

        let first_line = &message[..first_line_last_index - CRLF.len()];
        let mut parts = first_line.split(|&b| b == b' ');

        let method = Method::from_bytes(parts.next())?;

        let uri = Uri::from_bytes(parts.next())?;

        let version = Version::from_bytes(parts.next())?;

        let mut headers = Vec::new();
        loop {
            let line_index = Self::pos(&message[current_index..], CRLF);

            if line_index.is_none() {
                break;
            }

            let line_index = current_index + line_index.unwrap();

            if &message[current_index..current_index + 4] == b"\r\n\r\n" {
                break;
            }

            let line = &message[current_index..line_index];
            current_index = line_index;

            headers.push(line);
        }

        let headers = Headers::from_bytes(headers)?;

        let body = &message[current_index..];
        let body = Body::from_bytes(body);

        let html = Request::from(
            method,
            uri,
            version,
            headers,
            body,
        );

        Ok(html)
    }

    pub fn pos(message: &[u8], pattern: &[u8]) -> Option<usize> {
        message
            .windows(pattern.len())
            .enumerate()
            .find(|(_, window)| *window == pattern)
            .and_then(|(index, _)| {
                let new_index = index + pattern.len();

                if new_index >= message.len() {
                    None
                } else {
                    Some(new_index)
                }
            })
    }
}

impl std::fmt::Display for Request<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let format = format!("{} {} {}\r\n{}{}",
            self.method,
            self.uri,
            self.version,
            self.headers,
            self.body,
        );

        write!(f, "{}", format)
    }
}
