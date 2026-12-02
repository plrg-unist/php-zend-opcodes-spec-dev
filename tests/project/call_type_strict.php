<?php
declare(strict_types=1);
function floating(float $value): float { return $value; }
function returnsString($value): string { return $value; }
function acceptsString(string $value) { echo $value; }

echo floating(4), "|";
if (defined("CALL_TYPE_RETURN")) {
    returnsString(9);
} else {
    acceptsString(9);
}
