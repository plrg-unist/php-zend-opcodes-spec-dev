<?php
namespace Dispatch;

const SUBJECT = PHP_BINARY;
switch (SUBJECT) {
    case 1: case 2: case 3: case 4: echo "small/"; break;
    case 7: echo "seven/"; break;
    default: echo "other/";
}
echo match (SUBJECT) { 7 => "seven/", "seven" => "string/", default => "other/" };
switch (PHP_BINARY) {
    case "one": case "seven": echo "word\n"; break;
    default: echo "other\n";
}
