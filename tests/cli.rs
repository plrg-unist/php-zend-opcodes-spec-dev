use std::{io, path::Path, process::Command};

const VALID_LISTING: &str = "tests/project/array_operator_raw_keys.zop";

fn compile_listing(source: &Path, listing: &Path) -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let php = std::env::var_os("ZEND_SPEC_PHP")
        .unwrap_or_else(|| root.join("../php-src/sapi/cli/php").into_os_string());
    let extension = root.join("ext/modules/zend_opcodes.so");
    let export = Command::new(php)
        .args(["-n", "-d", "opcache.enable=0", "-d"])
        .arg(format!("extension={}", extension.display()))
        .arg("-d")
        .arg(format!("zend_opcodes.output={}", listing.display()))
        .arg("-l")
        .arg(source)
        .output()?;
    assert!(export.status.success(), "{export:?}");
    Ok(())
}

#[test]
fn fetch_constant_prints_the_cli_value() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/project/installation_php_binary.php");
    let path = dir.path().join("installation_php_binary.zop");
    compile_listing(&source, &path)?;
    for (json, expected) in [
        (r#""--json""#, b"--json".as_slice()),
        (r#""--help""#, b"--help"),
        (r#""""#, b""),
        (r#"{"bytes":[0,255]}"#, b"\0\xff"),
        (r#"{"stream":42}"#, b"Resource id #42"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .arg("--input")
            .arg(format!("constants.PHP_BINARY={json}"))
            .arg(&path)
            .output()?;
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, expected);
    }
    Ok(())
}

#[test]
fn json_reports_invalid_arguments() -> io::Result<()> {
    let listing = VALID_LISTING;
    for args in [
        &["--unknown", "--json", listing][..],
        &["--input", "--", "--unknown", "--json", listing],
        &[listing, listing, "--json"],
        &["--json", listing, "--input", "opline_size_bytes=0"],
        &["--json", listing, "--input", "opline_size_bytes=-1"],
        &["--json", listing, "--input", "opline_size_bytes=2147483648"],
        &[
            "--json",
            listing,
            "--input",
            "opline_size_bytes=18446744073709551617",
        ],
        &["--json", listing, "--input", "opline_size_bytes=1.5"],
        &["--json", listing, "--input", r#"opline_size_bytes="56""#],
        &["--json", listing, "--input", "opline_size_bytes=true"],
        &["--json", listing, "--input", "unknown=42"],
        &[
            "--json",
            listing,
            "--input",
            "opline_size_bytes=32",
            "--input",
            "opline_size_bytes=56",
        ],
        &[
            "--input",
            r#"constants.PHP_EXTENSION_DIR="A""#,
            "--input",
            r#"constants.PEAR_EXTENSION_DIR="B""#,
            "--json",
            listing,
        ],
        &["--json", listing, "--input"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .args(args)
            .output()?;
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty());
        let outcome: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(outcome["kind"], "tool_error");
        assert!(!outcome["message"].as_str().unwrap().is_empty());
    }
    Ok(())
}

#[test]
fn invalid_runtime_constants_fail_before_program_execution() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let table = dir.path().join("inputs.json");
    let listing = Path::new(env!("CARGO_MANIFEST_DIR")).join(VALID_LISTING);
    for (contents, overrides) in [
        (r#"{"TrUe":false}"#, &[][..]),
        (r#"{"A":1,"A":2}"#, &[]),
        (r#"{"A":{"alias":"B"}}"#, &[]),
        (r#"{"A":{"value":2,"deprecated":{"since":null}}}"#, &[]),
        (r#"{}"#, &["--input", "constants.NuLl=0"]),
        (r#"{}"#, &["--input", "constants.A=9223372036854775808"]),
        (r#"{}"#, &["--input", r#"constants.A={"float_bits":"xyz"}"#]),
        (
            r#"{"A":1,"B":{"alias":"A"}}"#,
            &["--input", "constants.A=1", "--input", "constants.B=true"],
        ),
    ] {
        std::fs::write(
            &table,
            format!(r#"{{"opline_size_bytes":32,"constants":{contents}}}"#),
        )?;
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .args(["--json", "--inputs"])
            .arg(&table)
            .args(overrides)
            .arg(&listing)
            .output()?;
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{output:?}"
        );
        let outcome: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(
            outcome["kind"], "tool_error",
            "{contents} {overrides:?}: {outcome}"
        );
    }
    Ok(())
}

#[test]
fn runtime_inputs_file_requires_named_fields_and_a_bounded_size() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("inputs.json");
    for (contents, detail) in [
        ("[32, {}]", "JSON object"),
        (r#"{"constants": {}}"#, "missing field"),
        (
            r#"{"opline_size_bytes":32,"opline_size_bytes":56,"constants":{}}"#,
            "duplicate field",
        ),
        (
            r#"{"opline_size_bytes":32,"constants":{},"extra":0}"#,
            "unknown field",
        ),
        (
            r#"{"opline_size_bytes":2147483648,"constants":{}}"#,
            "opline_size_bytes",
        ),
    ] {
        std::fs::write(&file, contents)?;
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .args(["--json", "--inputs"])
            .arg(&file)
            .arg(VALID_LISTING)
            .output()?;
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{output:?}"
        );
        let outcome: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(outcome["kind"], "tool_error", "{contents}: {outcome}");
        assert!(
            outcome["message"].as_str().unwrap().contains(detail),
            "{contents}: {outcome}"
        );
    }
    Ok(())
}

#[test]
fn opline_size_comes_from_the_input_file_and_accepts_overrides() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("inputs.json");
    std::fs::write(
        &file,
        r#"  {"constants":{"opline_size_bytes":9},"opline_size_bytes":2147483647}"#,
    )?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixtures = root.join("tests/project");
    let listing = dir.path().join("string_match.zop");
    compile_listing(&fixtures.join("string_match.php"), &listing)?;

    for (overrides, expected) in [
        (&[][..], "malformed"),
        (&["--input", "opline_size_bytes=1"], "php"),
        (&["--input", "opline_size_bytes=28"], "php"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .args(["--json", "--inputs"])
            .arg(&file)
            .args(overrides)
            .arg(&listing)
            .output()?;
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{output:?}"
        );
        let outcome: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(outcome["kind"], expected, "{outcome}");
        if expected == "malformed" {
            assert!(
                outcome["message"]
                    .as_str()
                    .unwrap()
                    .contains("outside the signed 32-bit range")
            );
        }
    }

    let lookup = dir.path().join("lookup.zop");
    let lookup_source = dir.path().join("lookup.php");
    std::fs::write(&lookup_source, "<?php echo opline_size_bytes;")?;
    compile_listing(&lookup_source, &lookup)?;
    let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
        .arg("--inputs")
        .arg(&file)
        .args(["--input", "opline_size_bytes=56"])
        .arg(lookup)
        .output()?;
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert_eq!(output.stdout, b"9");
    Ok(())
}

#[test]
fn help_lists_the_runtime_inputs() -> io::Result<()> {
    for args in [&["-h"][..], &["--help"], &["--json", "--help"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .args(args)
            .output()?;
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty());
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains("<FILE.zop>") && help.contains("--json"));
        for flag in ["--inputs <FILE>", "--input <KEY=JSON>"] {
            assert!(help.contains(flag), "help is missing {flag}");
        }
        assert!(help.contains("runtime-inputs.json"));
        assert!(!help.contains("--constant"));
    }
    Ok(())
}

#[test]
fn usage_errors_go_to_stderr() -> io::Result<()> {
    for (args, detail) in [
        (&[][..], "<FILE.zop>"),
        (&[""], "<FILE.zop>"),
        (&["--input"], "--input"),
        (
            &["--php-binary", "/example/php", VALID_LISTING],
            "unexpected argument '--php-binary'",
        ),
        (&["--unknown", "--inputs", "--json"], "--unknown"),
        (&["--unknown", "--", "--json"], "--unknown"),
        (&["one.zop", "two.zop"], "two.zop"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .args(args)
            .output()?;
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains(detail) && error.contains("--help"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn option_like_listing_paths_use_the_fixed_invocation_name() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    // Ordinary compiler output for <?php echo $argv[0];
    let listing = r#"zend-opcodes
main
body - {
  lines 1 2
  frame 1 cache 0
  locals 1 ["argv"]
  size 3 literals 2 children 0
  lit[0] = int(0)
  lit[1] = int(1)
  code
    0: T1 = FETCH_DIM_R CV0, lit[0] | line=1
    1: ECHO T1 | line=1
    2: RETURN lit[1] | line=2 ext=4294967295
}
end
"#;
    for (name, args) in [
        (
            "-help.zop",
            &[
                "-help.zop",
                r#"--input=constants.PHP_EXTENSION_DIR="A""#,
                r#"--input=constants.PEAR_EXTENSION_DIR="A""#,
            ][..],
        ),
        ("--json", &["--", "--json"][..]),
    ] {
        std::fs::write(dir.path().join(name), listing)?;
        let output = Command::new(env!("CARGO_BIN_EXE_zend-opcodes"))
            .current_dir(dir.path())
            .args(args)
            .output()?;
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"/test.php", "{output:?}");
    }
    Ok(())
}
