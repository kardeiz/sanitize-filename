use std::sync::OnceLock;

extern crate regex;
use regex::{Regex, RegexBuilder};

static ILLEGAL_RE: OnceLock<Regex> = OnceLock::new();
static CONTROL_RE: OnceLock<Regex> = OnceLock::new();
static RESERVED_RE: OnceLock<Regex> = OnceLock::new();
static WINDOWS_RESERVED_RE: OnceLock<Regex> = OnceLock::new();
static WINDOWS_TRAILING_RE: OnceLock<Regex> = OnceLock::new();

fn illegal_re() -> &'static Regex {
    ILLEGAL_RE.get_or_init(|| Regex::new(r#"[/\?<>\\:\*\|":]"#).unwrap())
}

fn control_re() -> &'static Regex {
    CONTROL_RE.get_or_init(|| Regex::new(r#"[\x00-\x1f\x80-\x9f]"#).unwrap())
}

fn reserved_re() -> &'static Regex {
    RESERVED_RE.get_or_init(|| Regex::new(r#"^\.+$"#).unwrap())
}

fn windows_reserved_re() -> &'static Regex {
    WINDOWS_RESERVED_RE.get_or_init(|| {
        RegexBuilder::new(
            r#"(?i)^(con|prn|aux|nul|com[0-9¹²³]|lpt[0-9¹²³]|conin\$|conout\$)(\..*)?$"#,
        )
            .case_insensitive(true)
            .build()
            .unwrap()
    })
}

fn windows_trailing_re() -> &'static Regex {
    WINDOWS_TRAILING_RE.get_or_init(|| Regex::new(r#"[\. ]+$"#).unwrap())
}

#[derive(Clone)]
pub struct Options<'a> {
    pub windows: bool,
    pub truncate: bool,
    pub replacement: &'a str,
}

impl<'a> Default for Options<'a> {
    fn default() -> Self {
        Options {
            windows: cfg!(windows),
            truncate: true,
            replacement: "",
        }
    }
}

pub fn sanitize<S: AsRef<str>>(name: S) -> String {
    sanitize_with_options(name, Options::default())
}

pub fn sanitize_with_options<S: AsRef<str>>(name: S, options: Options) -> String {
    let Options {
        windows,
        truncate,
        replacement,
    } = options;
    let name = name.as_ref();

    let name = illegal_re().replace_all(&name, replacement);
    let name = control_re().replace_all(&name, replacement);
    let name = reserved_re().replace(&name, replacement);

    let collect = |name: ::std::borrow::Cow<str>| {
        if truncate && name.len() > 255 {
            let mut end = 255;
            loop {
                if name.is_char_boundary(end) {
                    break;
                }
                end -= 1;
            }
            let name = String::from(&name[..end]);

            // Truncation can leave a trailing dot or space, which Windows
            // does not allow, so check again after cutting.
            if windows {
                let name = windows_trailing_re().replace(&name, replacement);
                let name = windows_reserved_re().replace(&name, replacement);
                String::from(name)
            } else {
                name
            }
        } else {
            String::from(name)
        }
    };

    if windows {
        let name = windows_reserved_re().replace(&name, replacement);
        let name = windows_trailing_re().replace(&name, replacement);
        collect(name)
    } else {
        collect(name)
    }
}

#[derive(Clone)]
pub struct OptionsForCheck {
    pub windows: bool,
    pub truncate: bool,
}

impl Default for OptionsForCheck {
    fn default() -> Self {
        OptionsForCheck {
            windows: cfg!(windows),
            truncate: true,
        }
    }
}

pub fn is_sanitized<S: AsRef<str>>(name: S) -> bool {
    is_sanitized_with_options(name, OptionsForCheck::default())
}

pub fn is_sanitized_with_options<S: AsRef<str>>(name: S, options: OptionsForCheck) -> bool {
    let OptionsForCheck { windows, truncate } = options;
    let name = name.as_ref();

    if illegal_re().is_match(&name) {
        return false;
    }
    if control_re().is_match(&name) {
        return false;
    }
    if reserved_re().is_match(&name) {
        return false;
    }
    if truncate && name.len() > 255 {
        return false;
    }
    if windows {
        if windows_reserved_re().is_match(&name) {
            return false;
        }
        if windows_trailing_re().is_match(&name) {
            return false;
        }
    }

    return true;
}

#[cfg(test)]
mod tests {
    use super::*;

    // From https://github.com/parshap/node-sanitize-filename/blob/master/test.js
    static NAMES: &'static [&'static str] = &[
        "the quick brown fox jumped over the lazy dog",
        "résumé",
        "hello\u{0000}world",
        "hello\nworld",
        "semi;colon.js",
        ";leading-semi.js",
        "slash\\.js",
        "slash/.js",
        "col:on.js",
        "star*.js",
        "question?.js",
        "quote\".js",
        "singlequote'.js",
        "brack<e>ts.js",
        "p|pes.js",
        "plus+.js",
        "'five and six<seven'.js",
        " space at front",
        "space at end ",
        ".period",
        "period.",
        "relative/path/to/some/dir",
        "/abs/path/to/some/dir",
        "~/.\u{0000}notssh/authorized_keys",
        "",
        "h?w",
        "h/w",
        "h*w",
        ".",
        "..",
        "./",
        "../",
        "/..",
        "/../",
        "*.|.",
        "./",
        "./foobar",
        "../foobar",
        "../../foobar",
        "./././foobar",
        "|*.what",
        "LPT9.asdf",
        "foobar...",
    ];

    static NAMES_CLEANED: &'static [&'static str] = &[
        "the quick brown fox jumped over the lazy dog",
        "résumé",
        "helloworld",
        "helloworld",
        "semi;colon.js",
        ";leading-semi.js",
        "slash.js",
        "slash.js",
        "colon.js",
        "star.js",
        "question.js",
        "quote.js",
        "singlequote'.js",
        "brackets.js",
        "ppes.js",
        "plus+.js",
        "'five and sixseven'.js",
        " space at front",
        "space at end",
        ".period",
        "period",
        "relativepathtosomedir",
        "abspathtosomedir",
        "~.notsshauthorized_keys",
        "",
        "hw",
        "hw",
        "hw",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        ".foobar",
        "..foobar",
        "....foobar",
        "...foobar",
        ".what",
        "",
        "foobar",
    ];

    static NAMES_IS_SANITIZED: &'static [bool] = &[
        true, true, false, false, true, true, false, false, false, false, false, false, true,
        false, false, true, false, true, false, true, false, false, false, false, true, false,
        false, false, false, false, false, false, false, false, false, false, false, false, false,
        false, false, false, false,
    ];

    #[test]
    fn it_works() {
        // sanitize
        let options = super::Options {
            windows: true,
            truncate: true,
            replacement: "",
        };

        for (idx, name) in NAMES.iter().enumerate() {
            assert_eq!(
                super::sanitize_with_options(name, options.clone()),
                NAMES_CLEANED[idx]
            );
        }

        let long = ::std::iter::repeat('a').take(300).collect::<String>();
        let shorter = ::std::iter::repeat('a').take(255).collect::<String>();
        assert_eq!(super::sanitize_with_options(long, options.clone()), shorter);

        // is_sanitized
        let options = super::OptionsForCheck {
            windows: true,
            truncate: true,
        };

        for (idx, name) in NAMES.iter().enumerate() {
            assert_eq!(
                super::is_sanitized_with_options(name, options.clone()),
                NAMES_IS_SANITIZED[idx]
            );
        }

        let long = ::std::iter::repeat('a').take(300).collect::<String>();
        assert_eq!(
            super::is_sanitized_with_options(long, options.clone()),
            false
        );
    }
    #[test]
    fn sanitizes_windows_superscript_device_names() {
        for name in ["COM¹", "COM²", "COM³", "LPT¹", "LPT²", "LPT³"] {
            for base in [name.to_owned(), name.to_ascii_lowercase()] {
                for extension in ["", ".txt", ".tar.gz"] {
                    let filename = format!("{base}{extension}");
                    for replacement in ["", "_"] {
                        let options = Options {
                            windows: true,
                            replacement,
                            ..Options::default()
                        };
                        assert_eq!(
                            sanitize_with_options(filename.as_str(), options),
                            replacement,
                            "reserved filename {filename:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_windows_superscript_device_names_as_sanitized() {
        let options = OptionsForCheck {
            windows: true,
            ..OptionsForCheck::default()
        };
        for name in ["COM¹", "COM²", "COM³", "LPT¹", "LPT²", "LPT³"] {
            for base in [name.to_owned(), name.to_ascii_lowercase()] {
                for extension in ["", ".txt", ".tar.gz"] {
                    let filename = format!("{base}{extension}");
                    assert!(
                        !is_sanitized_with_options(&filename, options.clone()),
                        "reserved filename {filename:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn sanitizes_windows_console_device_names() {
        let options = Options {
            windows: true,
            ..Options::default()
        };
        for name in ["CONIN$", "conout$.txt", "ConIn$.tar.gz"] {
            assert_eq!(sanitize_with_options(name, options.clone()), "");
            assert!(!is_sanitized_with_options(
                name,
                OptionsForCheck {
                    windows: true,
                    ..OptionsForCheck::default()
                }
            ));
        }
        // Only on Windows, and only as the whole base name.
        assert_eq!(
            sanitize_with_options(
                "CONIN$",
                Options {
                    windows: false,
                    ..Options::default()
                }
            ),
            "CONIN$"
        );
        assert_eq!(sanitize_with_options("myconin$", options), "myconin$");
    }

    #[test]
    fn truncation_does_not_leave_windows_trailing_dot() {
        let options = Options {
            windows: true,
            ..Options::default()
        };
        let name = format!("{}.txt", "a".repeat(254));
        let out = sanitize_with_options(&name, options);
        assert_eq!(out.len(), 254);
        assert!(is_sanitized_with_options(
            &out,
            OptionsForCheck {
                windows: true,
                ..OptionsForCheck::default()
            }
        ));
    }

    #[test]
    fn preserves_non_device_superscript_names_and_non_windows_names() {
        for name in [
            "COM⁴",
            "LPT⁵",
            "myCOM¹",
            "COM¹x",
            "COM¹²",
            "LPT³report",
            "COM10",
            "LPT10",
        ] {
            assert_eq!(
                sanitize_with_options(
                    name,
                    Options {
                        windows: true,
                        ..Options::default()
                    }
                ),
                name
            );
            assert!(is_sanitized_with_options(
                name,
                OptionsForCheck {
                    windows: true,
                    ..OptionsForCheck::default()
                }
            ));
        }
        for name in ["COM¹", "COM².txt", "COM³", "LPT¹", "LPT²", "LPT³.tar.gz"] {
            assert_eq!(
                sanitize_with_options(
                    name,
                    Options {
                        windows: false,
                        ..Options::default()
                    }
                ),
                name
            );
            assert!(is_sanitized_with_options(
                name,
                OptionsForCheck {
                    windows: false,
                    ..OptionsForCheck::default()
                }
            ));
        }
    }
}
