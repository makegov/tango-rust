//! Typed list values for query params the API reads as several values in one: [`Pipe`] for filters that match any of several values, [`Comma`] for the budget `*__in` filters.
//!
//! Each holds the encoded param, so a list is encoded where the option is set, by the contract's rule for that param, and the request builder sends the string as is.

use std::fmt;
use std::ops::Deref;

macro_rules! joined {
    ($(#[$meta:meta])* $name:ident, $sep:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
        pub struct $name(String);

        impl $name {
            /// The encoded param, as the request sends it.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl Deref for $name {
            type Target = str;

            fn deref(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_string())
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl<S: AsRef<str>> From<Vec<S>> for $name {
            fn from(values: Vec<S>) -> Self {
                values.as_slice().into()
            }
        }

        impl<S: AsRef<str>> From<&[S]> for $name {
            fn from(values: &[S]) -> Self {
                Self(
                    values
                        .iter()
                        .map(AsRef::as_ref)
                        .collect::<Vec<_>>()
                        .join($sep),
                )
            }
        }

        impl<S: AsRef<str>, const N: usize> From<[S; N]> for $name {
            fn from(values: [S; N]) -> Self {
                values.as_slice().into()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

joined!(
    /// A filter value the API matches any of: one string, sent as written, or a list, sent joined with `|`.
    ///
    /// Every filter typed `Option<Pipe>` takes either: `.uei("ABCDEF123456")`, `.uei(["ABCDEF123456", "GHIJKL789012"])`, or a `Vec`.
    /// A string already joined with `|` goes out unchanged. For a param set through an options type's `extra` map, `Pipe::from([..]).into()` gives the joined string.
    Pipe,
    "|"
);

joined!(
    /// A list the API reads comma-separated: one string, sent as written, or a list, sent joined with `,`.
    ///
    /// The budget-account `*_in` filters take one: `.agency_code_in(["020", "097"])` sends `agency_code__in=020,097`.
    Comma,
    ","
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe_joins_a_list_and_keeps_a_string() {
        assert_eq!(Pipe::from(["A", "B"]).as_str(), "A|B");
        assert_eq!(Pipe::from(vec!["A".to_string()]).as_str(), "A");
        assert_eq!(Pipe::from("A|B").as_str(), "A|B");
        assert_eq!(String::from(Pipe::from(["A", "B", "C"])), "A|B|C");
    }

    #[test]
    fn comma_joins_with_commas() {
        assert_eq!(Comma::from(["020", "097"]).as_str(), "020,097");
        assert_eq!(Comma::from(&["2024", "2025"][..]).to_string(), "2024,2025");
    }
}
