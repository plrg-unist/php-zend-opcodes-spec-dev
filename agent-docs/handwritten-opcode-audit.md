# Compiler reachability of hand-written opcode fixtures

This audit covers the 173 hand-written `.zop` fixtures present at commit `a87705e`. It compared their instructions, operands, literals, cache metadata and control flow with the pinned PHP 8.6 compiler and OPcache. The counts below describe that snapshot. Of the 173 audited listings, 45 remain. Four belong to the original group of 63 with an impossible operation. Three of those four remain in the semantics manifest, and the frame-boundary fixture runs in the loader suites. [Retirement decisions](handwritten-operation-replacements.md#retired-execution-fixtures) · [Fixture inventory](handwritten-opcode-fixtures.md) · [Compiler pin and profiles](fixture-compilation.md) · [Execution scope](../design-docs/scope.md)

| Finding | Fixtures |
| --- | ---: |
| [A compiler rule excludes a pattern in the operation under test](handwritten-operation-replacements.md), possibly also in setup | 63 |
| Only an opcode, operand or literal in the surrounding setup was shown to be compiler-impossible | 54 |
| Compiler-produced instructions with an extra startup entry in the listing header | 1 |
| PHP compilation reproduced the relevant pattern | 14 |
| Reachability of the exact combination remains open | 4 |
| The fixture deliberately tests rejection before execution | 37 |
| **Total** | **173** |

The former `global_empty_table.zop` requested an extra activation of `_SERVER` in its header. The PHP replacement emits the same sequence of 22 opcodes and prints `7:0:1\n` on Zend and the spec in both profiles. The pinned CLI activates `_SERVER` before compilation. The startup rule appends newly activated globals to the seven CLI globals in the order recorded by the exporter. [PHP replacement](../tests/project/global_empty_table.php) · [CLI startup](../../php-src/sapi/cli/php_cli.c#L934) · [Exporter](../ext/unit.c#L70) · [Startup rule](../spec/02-vm/19-globals.watsup#L3)

A compiler witness establishes that Zend can emit the pattern even if ordinary source under the two reference profiles usually yields other opcodes. The audit includes genuine witnesses requiring a PHP constant available before compilation, OPcache file caching, or an optimized unit that OPcache could not store in shared memory. A matching final PHP output alone does not establish that Zend selected the same instructions. The audit abstracts incidental paths, source lines and register numbers. Distinct literal indices can witness the same pattern when they preserve the array's identity and all relevant uses. A witness can establish an instruction sequence within a larger PHP program. [Constant substitution](../../php-src/Zend/zend_compile.c#L1695) · [OPcache persistence decision](../../php-src/ext/opcache/ZendAccelerator.c#L1622)

## Superglobals

**55 listings read a superglobal directly through a named compiled-variable slot (`CV`) in main.** Zend emits a global variable fetch such as `FETCH_R "_SERVER"` and supplies the result to the following operation. A `static` declaration or a `catch` variable can create a CV with that spelling, but a subsequent ordinary read still uses the global fetch. The 55 comprise 11 array fixtures, 18 dimension writes, 18 reference fixtures, seven server comparisons and `main_cli_slots.zop`. [Compiler variable lookup](../../php-src/Zend/zend_compile.c#L2963) · [Indirect variable access in main](../../php-src/Zend/Optimizer/zend_cfg.c#L403) · [Compiled server count](../tests/project/array_cli_host.php)

Seven `server_compare_*.zop` fixtures have complete PHP replacements using `$sourceServer = $_SERVER`. Those replacements reproduced Zend's stdout, stderr and status and the spec's outcome in both profiles. Other fixtures use the artificial CV together with another unproducible pattern. For example, two foreach listings execute a body effect between the reset and first fetch. The compiler fetches an element before executing the body. [Server comparison](../tests/project/server_compare_order.php) · [Compiled foreach rebind](../tests/project/ref_server_foreach_rebind.php) · [Foreach compilation](../../php-src/Zend/zend_compile.c#L6724)

## Findings that change what a fixture demonstrates

| Area | Finding and consequence | Examples |
| --- | --- | --- |
| Positional arguments and function caches | One retired fixture wrote position 2 before position 1, then made two different function names share a lookup cache entry. The compiler numbers positional sends in order. OPcache can reuse a direct-call cache for the same name. | [Compiled positional calls](../tests/project/call_positional_slots.php) · [Argument numbering](../../php-src/Zend/zend_compile.c#L3832) · [Function-name caches](../../php-src/Zend/Optimizer/compact_literals.c#L559) |
| Function entry | A body jumps back into its parameter-receive prologue. A PHP source label begins after the prologue. The reachable success case for an untyped `RECV` can also be tested by declaring `function again($x, int $y) {}` and calling `again(42)`. Zend and the spec checked the first argument and raised the same missing-argument error for the second in both profiles. | [Successful first receive](../tests/project/call_receive_before_missing.php) · [Parameter compilation](../../php-src/Zend/zend_compile.c#L9242) · [Receive dispatch](../../php-src/Zend/zend_execute.c#L4490) |
| References and result slots | Several listings manufacture a raw reference in a `T` temporary. The compiler emits a `V` result for `MAKE_REF`. Another fixture stores a post-increment's old value into the same CV being incremented, a result-slot optimization Zend explicitly excludes. | [Compiled by-value return](../tests/project/call_value_temporaries.php) · [Reference result convention](../../php-src/Zend/zend_compile.c#L2332) · [Post-increment exclusion](../../php-src/Zend/Optimizer/dfa_pass.c#L348) |
| Switch fallback and host data | `server_clock_dispatch_types.zop` uses switches as pure type tests and bypasses the loose comparisons. A PHP version produced the same native text, but the spec reached `UNSUPPORTED` at the genuine loose comparison of unknown clock data. The hand-written fixture therefore cannot establish the spec outcome for that PHP program. | [Compiled clock switch](../tests/project/server_clock_float_switch.php) · [Fallback comparisons](../../php-src/Zend/zend_compile.c#L6956) |
| Constant names and caches | Some audited listings shared an entry across unrelated constant names, or gave a fetch a display name unrelated to its lookup literal. These could return the wrong binding or change which deprecation was emitted. Valid source can still observe caching of a namespace fallback at a repeated instruction. | [Compiled constant lookups](../tests/project/constant_existence.php) · [Compiler-produced namespace case](../tests/project/review_constant_namespace_cache.php) |
| Array literals and dispatch tables | The compiler builds a nonempty switch or match table for its dispatch instruction. Several audited listings also read that table as ordinary array data, exposing byte displacements or a hand-set cursor. Two retired fixtures started a nonempty immutable array with an exhausted cursor. OPcache resets its cursor when it freezes the array. | [Jump-table decision](semantics-abstraction-review.md#3-native-byte-offsets-in-switch-and-match-tables) · [Table construction](../../php-src/Zend/zend_compile.c#L7254) · [Cursor fixture retirements](#php-replacements-for-the-54-fixtures-with-impossible-setup) · [OPcache persistence](../../php-src/ext/opcache/zend_persist.c#L100) |

The corresponding **mutable** cursor has a compiler witness. The retained mutable fixture comes from the two PHP source programs recorded below. Another PHP prelude supplied the exact NaN payload and negative zero in the original `binary64_payloads.zop`, reproducing all 12 material instructions. The codec suite now obtains those float literals from a single PHP source under OPcache. [Mutable cursor fixture and source](#retained-mutable-cursor-fixture) · [Object-to-array conversion](../../php-src/Zend/zend_hash.c#L3573) · [Binary64 fixture](../tests/project/binary64_payloads.php)

## Purpose and coverage

The 37 files under `tests/project/invalid/` at the audit baseline each checked a specific loader diagnostic. Two further malformed input variants exercised jump displacements outside the signed field width in otherwise loadable listings. The Rust validator tests the signed limits. The compiled string match also tests forward overflow at an instruction size of 1,073,741,824 bytes. The Rust unit tests also use handwritten input for codec and structural validation. One CLI integration test derives an executable constant-name lookup. Compiling `echo opline_size_bytes;` reproduced its tested fetch and echo. [Rejection fixtures](../tests/project/invalid/) · [Loader test procedure](extension-testing.md) · [CLI test](../tests/cli.rs#L158)

The former 56-byte jump-table fixture read a private table as a PHP array. A compiled `match` now exercises arm selection at that size. The literal-first `MUL` fixture tests execution of the supplied operand order. The dormant oversized call runs in the native loader and Rust round-trip suites to test field boundaries without allocating the frame. Compiled PHP observes how an immutable copy preserves deleted slots. [PHP match fixture](../tests/project/string_match.php) · [Operand-order decision](semantics-abstraction-review.md#8-mul-operand-order) · [Frame boundary](../tests/project/call_frame_bounds.zop) · [Literal mutability](semantics-abstraction-review.md#9-literal-array-immutability)

At the audit baseline, the cumulative suite passed 1,028 cases and covered all 4,739 structured spec instructions. The 269 PHP and 46 PHPT fixtures covered 4,505 instructions. The remaining 234 depended on hand-written listings. The suite used 172 of the 173 audited files. The binary64 listing runs in the codec suite. [Coverage procedure](differential-testing.md#spec-coverage) · [Codec suite](extension-testing.md)

For the 118 flagged fixtures, 84 manifest rows compare full PHP outcomes on the supplied listing. Zend and the spec agreed on stdout, stderr and exit status for every one of those rows in both profiles. Three other rows check a spec-only PHP outcome, 35 check an `UNSUPPORTED` outcome, and two check pre-execution rejection. [Semantics manifest](../tests/semantics.json) · [Comparison procedure](differential-testing.md#spec-executable-and-differential-suite)

Removing all 118 confirmed listings from the audited suite without replacements would lose 214 instructions of coverage. Removing just the 63 whose tested operation contains an impossible pattern would lose 87. Removing just the 55 with impossible setup or header metadata would lose 109. Eighteen more instructions are exercised by both groups and would be lost only if both groups went away. Of those 118 listings, 48 individually exercised at least one instruction no other baseline fixture covered. A source replacement can preserve coverage, as the compiled call demonstrates for the successful parameter receive. [Per-fixture exclusive steps](handwritten-opcode-fixtures.md) · [Function entry example](../tests/project/call_receive_before_missing.php)

## PHP replacements for the 54 fixtures with impossible setup

The suite now uses PHP source for 51 of these 54 fixtures. Two cursor fixtures were retired and `constant_reserved_names.zop` remains until milestone 4D. The final 47 replacements retain the output prefixes for all 26 unsupported cases and the fixed stdout, stderr and exit-status checks for 16 successful cases. Diagnostics cite the new PHP source lines. An empty-array rebinding case and the mutable-cursor regression cover the two cursor rules that would otherwise be lost in the combined change. At `fa918b5`, the 474 manifest cases covered all 4,485 spec instructions across both compiler profiles. [Test manifest](../tests/semantics.json) · [Mutable cursor fixture](#retained-mutable-cursor-fixture) · [Replacement inventory](handwritten-opcode-fixtures.md)

At `caa700c`, 46 of these 54 listings read `_SERVER` directly from a main compiled-variable slot. PHP emits a global fetch. Removing all 54 cases without replacements reduced coverage from 4,490 to 4,378 structured instructions. Temporary PHP replacements for 47 fixtures passed the manifest expectations at that revision in both profiles. Combining those 94 executions with the retained cases covered all 4,490 instructions. The 47 include `array_operator_host_union.zop` and exclude the seven listed below. [Per-fixture inventory](handwritten-opcode-fixtures.md) · [Differential test procedure](differential-testing.md#spec-coverage)

| Fixtures outside the batch of 47 | Count | Evidence and disposition |
| --- | ---: | --- |
| `cursor_layout_rebind.zop` | 1 | Compiled PHP advances a by-reference loop to each chosen key, makes a copy with a hole, rebinds the iterated variable, and prints the remaining keys. Both profiles reproduce `\|xy\|y\|\n`. The same PHP case rebinds a live loop to an empty array and checks that the old array’s remaining key is skipped. The old listing preset the internal cursors of three immutable literals. The suite now runs this PHP replacement. [Rebinding test](../tests/project/cursor_layout_rebind.php) |
| `dimension_write_server_append_unknown.zop`, `dimension_write_server_compound_time.zop` | 2 | In both profiles the compiled PHP replacements produced the same warning prefix on Zend and the spec using `/test.php` as the source filename. Each prints its marker (`A` or `T`) and the undefined-variable warning on line 2 before the spec stops as unsupported. Both listings have been replaced with PHP sources and their manifest rows use literal stdout strings. [Append case](../tests/project/dimension_write_server_append_unknown.php) · [Compound case](../tests/project/dimension_write_server_compound_time.php) · [Prefix comparison](../scripts/test_semantics.py#L387) |
| `array_operator_host_updates.zop` | 1 | Both this listing and `array_operator_host_union.zop` have been replaced with PHP source. The first checks the complete array-update output and the second checks the `11111|` prefix before the spec needs host information. The comparisons in both compiled listings already carry Zend’s finalized operand order. [Completed case](../tests/project/array_operator_host_updates.php) · [Unsupported case](../tests/project/array_operator_host_union.php) · [Binary operand reads](../spec/02-vm/00-core.watsup#L247) |
| `foreach_seeded_cursor.zop`, `literal_copy_cursor_immutable.zop` | 2 | Both were retired because they start a nonempty immutable literal with an exhausted cursor. OPcache resets that cursor when freezing the literal. Excluding the two together at `f61cd99` left 948 passing executions covering all 4,485 spec instructions. PHP using `end()` and `next()` on mutable arrays can reproduce both outputs. An existing PHP fixture separately demonstrates why immutable copies preserve deleted slots. After inserting the string keys `x` and `y`, `key($a)` returned `null` for the optimized literal with two holes and `'x'` for a dense literal with the same entries. The native codec suite runs that fixture in both profiles, and the semantics suite can adopt it when its array builtins are supported. [PHP fixture](../tests/project/cursor_layout_folded_holes.phpt) · [Copy rule](../spec/01-values/10-array-updates.watsup#L226) · [OPcache cursor reset](../../php-src/ext/opcache/zend_persist.c#L100) |
| `constant_reserved_names.zop` | 1 | Keep the listing until milestone 4D, then replace it with PHP using `define()`. The optimized listing emits `DECLARE_CONST` and already reproduces the complete diagnostic sequence and final lookup. The ordinary listing calls `define()`, which 4D adds to the spec. Ordinary `const` declarations cover several names, while attempting `const fAlSe = 11` fails during compilation. [Reserved names](../tests/project/constant_reserved_names.zop) · [Milestone 4D](semantics-roadmap.md#targets-and-acceptance) |

Three cases in the 47 needed source tests that preserve an intermediate state as well as the output. The compound-assignment and saturated-append fixtures take a reference to the relevant server key, unset the reference variable, copy the array and write another key to separate the copy. The write-only fixture assigns the value of a referenced unknown server entry to the key being checked, tests its existence and rebinds it. [Compound-assignment fixture](../tests/project/ref_server_pending_compound.php) · [Saturated append fixture](../tests/project/ref_server_saturated.php) · [Write-only fixture](../tests/project/ref_server_write_only.php) · [Writable server entries](../spec/02-vm/06-locations.watsup#L185) · [Compound assignment](../spec/02-vm/07-dimension-writes.watsup#L94) · [Append at the maximum key](../spec/02-vm/07-dimension-writes.watsup#L150)

The spec accepts the source filename and the CLI invocation path independently. A temporary native test extension supplied `/test.php` before PHP built `$argv`, used it for the four CLI server path entries, and supplied it as the opened filename before source compilation. In both profiles, executing PHP source and replaying its listing from different temporary paths gave `/test.php` for `$argv[0]`, `$_SERVER['argv'][0]`, the server paths, `__FILE__` and the warning. `__DIR__` was `/` and an extra script argument retained its value. With `file "/test.php"` in the handwritten append fixture, Zend and the spec produced identical warning prefixes. An earlier probe with a repository-relative name also matched direct PHP, listing replay and the spec in both profiles. [PHP's CLI arguments](../../php-src/main/php_variables.c#L682) · [Zend's compiled filename](../../php-src/Zend/zend_language_scanner.l#L578) · [Spec execution inputs](../spec/02-vm/00-core.watsup#L460)

All three fixture formats now use the fixed paths. ZOP omits the `file` header. The compiled CLI fixture checks the literal names and all four server pathname entries in both profiles. [Execution inputs](../design-docs/execution-io.md) · [CLI fixture](../tests/project/array_cli_arguments.php)

## PHP replacements for the 14 compiler-witnessed fixtures

Ten listings were replaced one for one with single-file PHP sources. Nine run in the semantics suite under both compiler profiles. The tenth tests the binary64 codec. The exporter omits the default ordinal cursor. The spec now uses the same default for an omitted cursor and an explicit `cursor=0`. Positive ordinals still select the corresponding bucket, and explicit physical positions retain their index, including zero. The full suite passed 954 executions and covered all 4,454 spec instructions. [Exporter](../ext/text.c#L334) · [Cursor rule](../spec/01-values/15-table-positions.watsup#L39)

| Decision | Fixtures and evidence |
| --- | --- |
| Replaced seven with PHP | `foreach_empty_positions` exercises an empty loop, a deletion, and a second loop over the surviving entry. In `addition_after_echo`, OPcache emits an `ADD` of literals 3 and 4 after the binary output prefix. For `nan_xor_array`, a namespaced `NAN` read accepts the original bit pattern through the manifest inputs. `numeric_caught_warning`, `concat_float_after_warning`, `environment_concat_conversion` and `handwritten` preserve the original outputs or warning prefixes. [Execution cases](../tests/semantics.json) · [CLI example](../README.md#print-and-run-a-listing) |
| Replaced three with PHP and verified the emitted literals or lookup | `binary64_payloads` checks that the optimized listing contains the signed NaN payload at key 7 and negative zero at key −2. The fixture also repacks the values and checks the exact output bytes. `shared_array_identity` preserves shared and distinct NaN-containing arrays and all six comparison results, `111011`. In `installation_php_binary`, the namespaced read keeps the runtime lookup in both profiles and observes an input override. [Binary64 fixture](../tests/project/binary64_payloads.php) · [Array identity fixture](../tests/project/shared_array_identity.php) · [Constant lookup fixture](../tests/project/installation_php_binary.php) · [CLI tests](../tests/cli.rs) |
| Keep two by agreement | `literal_copy_cursor_mutable` observes deleted slots and advanced cursors. `array_operator_raw_keys` preserves the string key `"1"` alongside integer key `1` in an array literal. For each fixture, a preparation file and a main file reproduce the listing byte for byte. [Cursor sources](#retained-mutable-cursor-fixture) · [Raw key sources](handwritten-operation-replacements.md#reproducing-the-raw-array-key-fixture) |
| Use of a two-file compiler export proposed | `array_literal_shared_layout` loads a shared child with only key 0 present and a next append key of 9. A preparation file creates this state before the main file is compiled. The proposed replacement uses that export as the listing. [Shared child](../tests/project/array_literal_shared_layout.zop) |
| Retired the dormant magic method | The private `__wakeup` visibility warning in `hidden_magic_method.zop` arose during compilation or listing reconstruction. The project retired this fixture and its native warning expectation along with `eager_class.php`, `dormant_class.php` and the pre-execution class check. [Coverage after retirement](#coverage-with-the-class-fixtures-omitted) |

### Compilation warning in the dormant class

In both compiler profiles, Zend reports the private `__wakeup` declaration at `/test.php` on line 5. Our loader repeats the visibility check outside active compilation, before the main script executes, so Zend reports `Unknown` on line 0. The semantics runner already discards output from the initial source compilation. Its Zend reference run includes output from loading the listing, and the native round-trip test compares the entire output of both runs. The agreed execution boundary excludes this compilation warning in both forms. [Compiler](../../php-src/Zend/zend_compile.c#L9320) · [Loader](../ext/unit.c#L452) · [Semantics runner](../scripts/test_semantics.py#L371) · [Native comparison](../scripts/zend_fixtures.py#L147)

A handler installed by `auto_prepend_file` received `E_WARNING` with the respective locations in both profiles. Registering it in main came too late. In a separate run with the default handler, an `echo` in main that read `error_get_last()['line']` printed `5` for source and `0` for listing replay. Both probes depend on compilation effects and fall outside the differential suite. The spec starts with an empty last-error record. [Execution policy](semantics-scope.md#execution-policy) · [Runtime diagnostics in milestone 6](semantics-roadmap.md#L46)

### Corpus audit of compilation and loading

At `db0a683` the corpus contained 491 fixtures. A temporary native extension marked both output streams immediately before returning the finalized unit to Zend. Across both compiler profiles, the audit covered 860 source runs, 908 valid listing loads and 704 native runs with the semantics manifest's inputs. Only `hidden_magic_method.zop` produced output during compilation or loading. The 37 malformed listings each produced their expected rejection in both profiles. No fixture calls `error_get_last()` or installs a PHP handler to capture a compilation warning. [Native compile hook](../ext/zend_opcodes.c#L125) · [Malformed listings](handwritten-opcode-fixtures.md#structural-rejection-fixtures)

- **Class declarations.** Milestone 1 added `eager_class.php` to exercise the original stop before main for an unconditional, top-level class declaration. In both profiles main contained only `ECHO "main"` and `RETURN`. Zend printed `main` and exited 0. Removing the unused declaration left the compiled main body byte-identical. Execution now enters main directly, including when the finalized unit contains classes. [Execution entry](../spec/02-vm/00-core.watsup#L460)
- **Lazy superglobals.** The exporter records which of `$_REQUEST` and `$_ENV` compilation activated and their insertion order. The spec seeds `$GLOBALS` from those rows. Two semantics fixtures arrange references in an untaken branch and inspect the order at runtime. The codec also tests presence and absence. In a separate PHP probe, swapping two references inside `if (false)` produced byte-identical optimized listings apart from the two `autoglobal` rows. Both Zend and the spec then printed the last two names in reverse order. This is a compiler side effect carried explicitly in the input. [Startup order](../tests/project/global_startup_order.phpt#L5) · [Snapshot order](../tests/project/review_autoglobal_snapshot_order.phpt#L5) · [Codec presence](../tests/project/autoglobals.php#L3) · [Codec absence](../tests/project/autoglobals_unused.php#L2) · [Exporter](../ext/unit.c#L68) · [Spec initializer](../spec/02-vm/19-globals.watsup#L3)
- **Optimizer choice.** The codec fixture `folded_branch.phpt` opens the exported listing and checks that only the ordinary profile retains a conditional jump with a literal operand. It is absent from the semantics manifest. The VM rules execute the instructions present in each listing. [Profile assertion](../tests/project/folded_branch.phpt#L13)
- **Other input checks.** The halt-offset fixtures read the offset supplied in the unit. The spec initializes the file-specific constant from that number. Structural rejection, the valid frame boundary and deep nesting exercise the listing tools. The `string_match.php` manifest also has a validator-only case for an unrepresentable jump displacement. The `eval_after_echo.php` case checks that execution preserves earlier output and stops when it reaches the instruction that would compile more source. [Halt-offset rule](../spec/02-vm/20-constants.watsup#L11) · [Runtime lookup](../tests/project/constant_halt_initializer.php) · [Frame bound](../tests/project/call_frame_bounds.zop) · [Nested unit](../tests/project/deeply_nested_unit.phpt) · [Displacement check](../tests/semantics.json#L413) · [Eval case](../tests/project/eval_after_echo.php)

### Coverage with the class fixtures omitted

At `db0a683`, all 948 semantics executions passed and covered 4,474/4,474 spec instructions. Omitting only `eager_class.php` cost no coverage. Omitting only `hidden_magic_method.zop` left one instruction uncovered. Omitting both left two instructions uncovered, the fallback returning `false` in `$dormant_class` and the return of `UNSUPPORTED` before main in `$execute`.

The project retired all three fixtures and removed the class check from `$execute`. Both compiler profiles emitted a jump over the two `DECLARE_CLASS` instructions in `dormant_class.php`. Other PHP fixtures already exercise a jump over unsupported instructions. The remaining 942 semantics executions cover 4,461/4,461 instructions. In separate probes, unused classes allowed main to print `main` and exit 0. Reaching `NEW` after that output returned `UNSUPPORTED` with the output preserved. Add class-specific execution fixtures when supported opcodes exercise class behavior. [Execution entry](../spec/02-vm/00-core.watsup#L460) · [Reached class lookup](../tests/project/deferred_class_lookup.php) · [Branch over partial-call instructions](../tests/project/foreach_partial_call_targets.phpt#L19)

### Execution checks after removing the class check

At `a733df8`, the entry rule had no other test for unsupported declarations or instructions elsewhere in the unit. In both profiles, Zend and the spec agreed on an uncalled generator with an unknown parameter class, an untaken branch containing `NEW`, an unused catch handler, and a call that supplied an argument and skipped its `new Missing` default. The ordered `autoglobal` rows initialize the global symbol table. Structural validation checks all bodies before execution. [Execution entry](../spec/02-vm/00-core.watsup#L460) · [Global initialization](../spec/02-vm/17-symbol-table.watsup#L84) · [Structural validation](../src/validate.rs#L55)

- **Offset keys.** With `$key =& $_SERVER['REQUEST_TIME']` and `$value = $argc`, Zend returns false for `isset($value[$key])`. The former host-value check stopped before the integer-container rule. Reads, tests and unsets now fetch their operands and use the container's type to decide whether the key matters. An integer key always misses in an empty or string-keyed array. A quiet lookup or unset can finish in that case. An ordinary read needs the integer for its missing-key warning, and a float key can require a value-dependent conversion diagnostic. When an unset depends on the value of an environment entry, it preserves any preceding undefined-key warning. [Offset reads](../spec/02-vm/05-array-reads.watsup#L90) · [Unset](../spec/02-vm/07-dimension-writes.watsup#L190) · [PHP regression](../tests/project/host_offset_keys.php)
- **Supplied `mixed` arguments.** Zend's `RECV 1, 1022` accepts every ordinary PHP value. The former success rule stopped at a declared `mixed` parameter. The spec now uses the instruction's type mask and gives the usual missing-argument error when the caller omits a required argument. A listing may omit the mask as shorthand for 1022. [Receive rule](../spec/02-vm/24-direct-calls.watsup#L118) · [Native listing shorthand](../ext/instructions.c#L429) · [Zend all-types handler](../../php-src/Zend/zend_vm_def.h#L5773) · [PHP regression](../tests/project/call_mixed_parameter.php)
- **Direct call target kind.** The validator rejects a specialized direct call whose target has the wrong kind. Execution no longer repeats the two checks for `DO_ICALL` and `DO_UCALL`. Invocation still checks attributes when they can produce a call-site diagnostic, including calling a deprecated function and discarding a `#[NoDiscard]` result. [Invocation rule](../spec/02-vm/24-direct-calls.watsup#L103) · [Validator](../src/validate/calls.rs#L619) · [Malformed call fixture](../tests/project/invalid/call_wrong_dispatch.zop)

## PHP replacements for the four unverified combinations

The original audit left the complete opcode sequence unverified in four listings. Each now has a single-file PHP replacement that exercises the operation and preserves the original stdout bytes in both profiles. The semantics suite passed all 954 executions and covered all 4,454 instructions. [Original per-fixture assessments](handwritten-opcode-fixtures.md#original-audit)

| PHP fixture | What it tests |
| --- | --- |
| [dimension_write_temporary.php](../tests/project/dimension_write_temporary.php) | A by-value function return supplies the writable temporary for `FETCH_DIM_RW` and pre-increment. A post-increment on the original array provides the second observation. Both profiles print `42\|41` followed by `41\|42`. |
| [shared_array_fanout.php](../tests/project/shared_array_fanout.php) | Eighteen doublings of the same child produce a shared literal graph under OPcache. Two indexed reads compare the children by identity. A helper counts that same graph through its parameter. Both profiles print `21`. |
| [standalone_branches.php](../tests/project/standalone_branches.php) | Ordinary compilation keeps the unreachable echo after the function returns. Guarding an integer argument to 7 and adding the count of seven elements gives optimized `ADD` of two literal sevens inside the skipped branch. Both stdin variants print the original four bytes. |
| [array_compare_literals.php](../tests/project/array_compare_literals.php) | PHP compares integer key `1` with padded string key `"01"`, compares arrays with different append histories, and distinguishes shared from distinct NaN-containing arrays. The manifest supplies the original NaN bits. These operations reproduce all five output lines. |

Two exact comparisons from the original array listing now run in the retained `array_operator_raw_keys.zop` fixture. Its preparation file creates the raw string key `"1"` and a one-entry array whose internal cursor is past the end. The compiler preserves the latter as `next=5; cursor=1`. The main file compares the prepared arrays with an array keyed by integer `1`. The two new output lines are `1111` and `11`. [Prepared-array sources and listing](handwritten-operation-replacements.md#reproducing-the-raw-array-key-fixture)

## Retained mutable cursor fixture

Keep `literal_copy_cursor_mutable.zop` as a compiler-produced fixture under the [multi-file source policy](differential-testing.md). Zend’s ordinary compiler emitted the entire listing from the PHP programs below. The first loop still prints `acefghxy` after copying a mutable mixed literal with an exhausted cursor. In the second case, deleting key `4` leaves two entries and an exhausted cursor at physical position 3. Inserting `skipped` and `x` converts the packed array to a mixed table. The rebinding loop prints only `x`. Moving the cursor to the number of surviving entries, 2, would print `skippedx`. Zend can prepare this state in a standalone PHP fixture. The current opcode spec stops at the `next()` call in both compiler profiles. [Compiler-emitted fixture](../tests/project/literal_copy_cursor_mutable.zop) · [Cursor compaction](../spec/01-values/15-table-positions.watsup#L33)

At `ac5c5ce`, the other 473 manifest cases covered 4,469 of 4,474 spec instructions. The five unique to this fixture read the mixed literal’s layout and deleted slots, read a physical cursor position, and preserve an exhausted cursor during compaction. Removing just `position=3` from the listing changed the second line from `x` to `02skippedx` on both Zend and the spec. A single PHP file that advanced the cursors with `next()` produced both original output lines on Zend in both profiles. The two-file preparation below reproduced the checked-in listing byte for byte under ordinary compilation. Default OPcache kept runtime lookups for the prepared constants. [Literal layout](../spec/01-values/10-array-updates.watsup#L61) · [Cursor handling](../spec/01-values/15-table-positions.watsup#L33)

To regenerate the fixture, save the first fragment as `prepare.php` and set the native CLI’s `auto_prepend_file` to its absolute path. The object constants let the compiler reuse the prepared arrays with their cursors and deleted slots.

```php
<?php
$mixed = array_fill_keys(range('a', 'h'), true);
unset($mixed['b'], $mixed['d']);
end($mixed);
next($mixed);
define('MIXED_HOLDER', (object) $mixed);
const MIXED_INPUT = (array) MIXED_HOLDER;

$packed = [7, 8, 9, 10, 11];
unset($packed[1]);
next($packed);
next($packed);
unset($packed[3]);
define('PACKED_HOLDER', (object) ['items' => $packed]);
const PACKED_PROPERTIES = (array) PACKED_HOLDER;
const PACKED_INPUT = PACKED_PROPERTIES['items'];
```

Execute the second fragment with OPcache disabled and the native exporter enabled. Set `zend_opcodes.output` to the destination listing. [Exporter invocation](../README.md)

```php
<?php
$replacement = MIXED_INPUT;
$replacement['x'] = true;
$replacement['y'] = true;
$array = [0];
$first = true;
foreach ($array as $key => &$value) {
    if ($first) {
        $first = false;
        $array = $replacement;
        unset($replacement);
        continue;
    }
    echo $key;
}
echo "\n";
unset($value);

$replacement = PACKED_INPUT;
unset($replacement[4]);
$replacement['skipped'] = 8;
$replacement['x'] = 10;
$array = ['start' => 0];
foreach ($array as $key => &$value) {
    if ($key === 'start') {
        $array = $replacement;
        unset($replacement);
    } else {
        echo $key;
    }
}
echo "\n";
```
