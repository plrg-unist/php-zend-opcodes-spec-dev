<?php
echo (int) array_key_exists("_ENV", $GLOBALS), (int) array_key_exists("_REQUEST", $GLOBALS), ":",
     (int) array_key_exists("_GET", $GLOBALS), (int) array_key_exists("_FILES", $GLOBALS), ":",
     (int) (count($argv) === $argc), "\n";
echo $argc, ":", gettype($argc), "\n";
$other = $argc;
$argc = false;
$argv = "\0\xff";
echo $other, ":", gettype($argc), ":", gettype($argv), ":", $argv;
