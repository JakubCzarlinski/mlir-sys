use core::fmt;

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Library {
    Static(String),
    Dynamic(String),
}

impl fmt::Display for Library {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(name) => write!(formatter, "static={name}"),
            Self::Dynamic(name) => write!(formatter, "dylib={name}"),
        }
    }
}

pub(crate) fn parse(contents: &str) -> Result<Vec<Library>, String> {
    let mut libraries = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        let entry = line.trim();
        if entry.is_empty() {
            continue;
        }
        let invalid = || {
            format!(
                "invalid link manifest entry on line {}: {entry:?}",
                index + 1
            )
        };
        let (kind, name) = entry.split_once('=').ok_or_else(invalid)?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_-.+".contains(&byte))
        {
            return Err(invalid());
        }
        libraries.push(match kind {
            "static" => Library::Static(name.into()),
            "dylib" => Library::Dynamic(name.into()),
            _ => return Err(invalid()),
        });
    }
    if libraries.is_empty() {
        return Err("link manifest contains no libraries".into());
    }
    Ok(libraries)
}

#[cfg(test)]
mod tests {
    use super::{Library, parse};

    #[test]
    fn preserves_library_order_and_repeated_entries() {
        let libraries = parse("static=MLIRIR\nstatic=LLVMSupport\ndylib=m\nstatic=MLIRIR\n")
            .expect("valid ordered link manifest");
        assert_eq!(
            libraries,
            vec![
                Library::Static("MLIRIR".into()),
                Library::Static("LLVMSupport".into()),
                Library::Dynamic("m".into()),
                Library::Static("MLIRIR".into()),
            ]
        );
        assert_eq!(libraries[0].to_string(), "static=MLIRIR");
        assert_eq!(libraries[2].to_string(), "dylib=m");
    }

    #[test]
    fn accepts_crlf_blank_lines_and_native_library_names() {
        assert_eq!(
            parse("\r\n static=clang_rt.builtins-x86_64 \r\ndylib=c++\r\n")
                .expect("valid library names"),
            vec![
                Library::Static("clang_rt.builtins-x86_64".into()),
                Library::Dynamic("c++".into()),
            ]
        );
    }

    #[test]
    fn rejects_empty_manifests() {
        for contents in ["", " \n\r\n"] {
            assert_eq!(
                parse(contents).expect_err("empty manifest must fail"),
                "link manifest contains no libraries"
            );
        }
    }

    #[test]
    fn rejects_malformed_entries_with_line_numbers() {
        for entry in [
            "LLVMCore",
            "static=",
            "unknown=LLVMCore",
            "static=../LLVMCore",
            "static=LLVM Core",
            "static=LLVMCore=dylib",
            "static=LLVMCore\0",
            "static=LLVMCore\rcargo:rustc-link-lib=dylib=m",
        ] {
            let error =
                parse(&format!("dylib=m\n{entry}\n")).expect_err("malformed entry must fail");
            assert!(error.contains("line 2"), "{entry:?}: {error}");
        }
    }
}
