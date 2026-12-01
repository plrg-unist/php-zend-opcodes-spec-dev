<?php
echo "A";
$value = $argv && $argc;
echo (int) $value;
$empty = [];
$steps = 0;
$nonempty = $argv ?: ++$steps;
$coalesced = $empty ?? ++$steps;
$fallback = $empty ?: ++$steps;
echo ":", (int) is_array($nonempty), ":", count($coalesced), ":", $fallback, ":", $steps, "\n";
