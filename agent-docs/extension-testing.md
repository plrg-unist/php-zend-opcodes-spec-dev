# Testing the opcode printer and loader

These checks cover native opcode printing and loading on the pinned engine. The Cargo integration test uses the same corpus and PHP helper. [Local corpus](test-corpus.md) · [AST tests](opcode-ast.md#tests) · [Future spec comparisons and VM observation](differential-testing.md)

The codec suite uses the engine's own predefined constants. On a differential run, the fixture driver passes a resolved JSON table to the native listing loader through `zend_opcodes.constants_file`. The loader installs it for that request, keeps the unit's compiler halt offset, and restores the original registry at shutdown. Stream values must designate live native streams. [Native constant loader](../ext/constants.c) · [Fixture driver](../scripts/zend_fixtures.py) · [Per-run inputs](differential-testing.md)

## Test script

The executable Python script recursively discovers every `.php`, `.phpt` and `.zop` file under `tests/` in sorted order. Each fixture runs in a fresh temporary directory for each profile. Keep expectations with the fixtures so the runner can use the same checks regardless of filename. [Test script](../scripts/test_extension.py)

Use standalone PHP source or the bytes of a PHPT's `--FILE--` section. The driver sets `ZEND_OPCODES_TEST_PROFILE` when exporting source. The extension then supplies `/test.php` for both the compiler filename and CLI invocation path. Loading a listing supplies the same names. Each process reads its own temporary input file. For simple `TEST`/`FILE`/`EXPECT` PHPTs, check the reference against the bundled expectation. Mixed-stream PHPT expectations and additional sections need the upstream runner. Standalone fixtures can exercise both streams and nonzero status. [Local corpus](test-corpus.md)

An optional `<fixture>.out` file gives the exact stdout bytes, with empty stderr and exit status zero. The native and Cargo suites use this check for both PHP sources and opcode listings. [Binary output example](../tests/project/addition_after_echo.php) · [Expected bytes](../tests/project/addition_after_echo.php.out)

## Two checks per PHP fixture

For each fixture, run the ordinary and default-optimized profiles. Each fixture/profile pair needs two fresh PHP processes. The runner sets `ZEND_OPCODES_TEST_PROFILE` in each child so a fixture can check a profile-specific expectation independently of PHP's configuration. Keep both opcode listings in temporary files so program stdout and stderr can be compared independently. [Compiler profiles](fixture-compilation.md)

1. Compile the PHP source, have the printer write its finalized unit to file A, then execute the original unit. Capture stdout, stderr and exit status.
2. Load A into native Zend structures. Before execution, use the same printer to write the reconstructed main body, declarations and metadata to file B. Execute the loaded unit with the same inputs, runtime settings and logical filename. Loading consumes A independently of the original PHP source and bypasses further optimization.

Require successful printing and loading and byte-for-byte equality of A and B. Compare stdout, stderr and exit status directly except where the semantics manifest gives exact source and reload observations for that fixture and compiler profile. Report the fixture, profile and failed comparison and return a failing status on a mismatch. Canonical listings use body-local indices and stable declaration order. Preserve instruction and literal-pool order. [Approved array-read difference](../design-docs/array-reference-reads.md)

To observe a PHP source fixture’s return value, a wrapper can `require` the source and write `serialize($result)` to a separate file. The native extension loads a `.zop` listing as the primary script, whose return value the ordinary CLI discards. [Native compile hook](../ext/zend_opcodes.c#L83) · [CLI execution](../../php-src/main/main.c#L2666)

A round trip can pass if both sides omit the same information. Conversely, two programs can give the same result for an input while differing on an unexecuted branch. Give branching fixtures inputs that exercise each relevant path. In a source-side check on both profiles, two PHP programs printed `done`, wrote nothing to stderr and exited `0`. Their separately captured return arrays distinguished `['answer' => 41]` from `['answer' => 42]`.

## Hand-written listings

Load a `.zop` fixture directly, then reload its canonical printout. Compare the two printouts, stdout, stderr and exit status. The input may use any whitespace the loader accepts.

For an intentionally invalid listing, `name.zop.error` gives a diagnostic excerpt expected on stderr. Run these listings with `php -l` so the program body cannot execute. Require a failing exit, the CLI's `Errors parsing <path>` line on stdout, and no emitted listing. Each listing accepts at most one companion. [Rejection fixtures](../tests/project/invalid)

The execution comparison covers runtime effects. Compiler-only diagnostics (such as a deprecation during parsing) occur in the source process. A fixture that reads its own file bytes also needs special treatment because the second process reads a listing at that path.
