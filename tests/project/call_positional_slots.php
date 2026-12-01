<?php
function digits($first, $second) { return $first * 10 + $second; }
function difference($first, $second) { return $first * 10 - $second; }

echo digits(7, 3), '|', digits(4, 1), '|', difference(4, 1), "\n";
