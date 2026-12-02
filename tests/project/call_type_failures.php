<?php
function nullable(?int $x) {}
function integer(int $x) {}
function possibly(int|string|false|null $x) {}
function booleans(bool $x) {}
function trueOnly(true $x) {}
function nullOnly(null $x) {}
function iterableArg(iterable $x) {}
function methods(callable $x) {}
function compound((A&B)|C|null $x) {}
function intersection((A&B)|null $x) {}
function unknown($x): ?int { return $x; }
function missing(): int {}
function missingMixed(): mixed {}
function typedClock(&$x): string { return $x; }
function impossibleClock(): array {
    $clock = &$_SERVER["REQUEST_TIME"];
    return $clock;
}
function privateArgument(#[SensitiveParameter] array $clock) {}
function neverReturns(): never {}
function emptyValue(): ?int { return $unassigned; }

switch (defined("CALL_TYPE_MODE") ? CALL_TYPE_MODE : "nullable") {
case "nullable": nullable([]); break;
case "integer": integer("9tail"); break;
case "range": integer(1e99); break;
case "possibly": possibly([]); break;
case "bool": booleans(null); break;
case "true": trueOnly(false); break;
case "null-only": nullOnly(false); break;
case "iterable": iterableArg(false); break;
case "callable": methods(4); break;
case "array-callable": methods(["Example", "method"]); break;
case "lookup": methods("missing_function"); break;
case "host-callable": methods($_SERVER); break;
case "env-callable": methods($_ENV); break;
case "env-pair":
    $class = &$_SERVER["ZOP_TEST_CLASS"];
    methods([&$class, "createFromFormat"]);
    break;
case "env-extra":
    $env = $_ENV;
    $env["extra"] = 1;
    methods($env);
    break;
case "env-deleted":
    $env = $_ENV;
    unset($env[1]);
    methods($env);
    break;
case "env-non-string":
    $env = $_ENV;
    $env[0] = 3;
    methods($env);
    break;
case "missing-mixed": missingMixed(); break;
case "host-return-error": impossibleClock(); break;
case "host-arg-error": $clock = &$_SERVER["REQUEST_TIME_FLOAT"]; privateArgument($clock); break;
case "host-return": $clock = &$_SERVER["REQUEST_TIME"]; typedClock($clock); break;
case "host": integer($_SERVER["PATH"]); break;
case "compound": compound(null); compound(1); break;
case "intersection": intersection(null); intersection([]); break;
case "return": unknown("no"); break;
case "missing": missing(); break;
case "never": neverReturns(); break;
case "undefined": emptyValue(); break;
}
