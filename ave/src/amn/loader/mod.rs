pub use loader::*;
pub use shared_loader::*;

mod loader;
mod shared_loader;

#[cfg(test)]
mod tests {
    use std::io::{Cursor, prelude::BufRead};

    use super::*;
    use crate::{
        amn::{BasicParser, ParseError, StreamError, Streamer, asset},
        sync,
    };

    struct StringParser {}

    impl BasicParser for StringParser {
        type Parsed = String;

        fn parse(&self, r: &mut dyn BufRead) -> Result<String, ParseError> {
            let mut s = String::new();
            r.read_to_string(&mut s)
                .map_err(|e| ParseError::InvalidFormat(e.to_string()))?;
            Ok(s)
        }
    }

    struct MockStreamer {}

    impl Streamer for MockStreamer {
        fn stream(&self, path: &String) -> Result<Box<dyn BufRead>, StreamError> {
            if path.starts_with("str:") {
                return Ok(Box::new(Cursor::new(path.as_bytes()[4..].to_vec())));
            }
            Err(StreamError::NotFound(path.clone()))
        }
    }

    /// Test that just loading once works across schedules.
    #[test]
    fn main_thread_loads_once() {
        sync::model(1000, || {
            let loader = Loader::new().unwrap();

            loader.push_streamer(MockStreamer {});
            loader.replace_parser(StringParser {});

            let string = loader.load::<String>("str:Hello world");

            match string.get() {
                Ok(s) => assert_eq!(s, "Hello world"),
                Err(asset::Error::Loading) => {
                    // It's OK
                }
                unexpected => panic!("Didn't expect {unexpected:?}"),
            }
        });
    }
}
