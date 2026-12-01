<?php
$seconds =& $_SERVER["REQUEST_TIME"];
$fraction =& $_SERVER["REQUEST_TIME_FLOAT"];
$ambient =& $_ENV["ZEND_DISPATCH_TEST"];

$float = is_float($fraction) ? 0.5 : 1;
switch ($float) {
    case 1: case 2: case 3: case 4: case 5: echo "wrong/"; break;
    default: echo "long/";
}
$integer = is_int($seconds) ? 42 : "x";
switch ($integer) {
    case "x": case "y": echo "wrong/"; break;
    default: echo "string/";
}
echo match ($fraction) { 1, "x" => "wrong/", default => "float/" };
echo match ($seconds) { "x", "y" => "wrong/", default => "integer/" };
echo match ($ambient) { 1, 2 => "wrong\n", default => "optional\n" };
