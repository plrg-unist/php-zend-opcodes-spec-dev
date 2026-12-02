<?php
function &getg() { global $g; return $g; }
function readBoth($key) {
    take(getg()[0]);
    take(getg()[$key]);
}
function take($value) { echo $value ?? 'null', "\n"; }

$g = [7];
readBoth(0);
