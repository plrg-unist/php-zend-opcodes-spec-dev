<?php
namespace Comparisons;

$integer = [1 => 'v'];
$text = ['01' => 'v'];
echo $integer != $text, $integer !== $text, $integer <=> $text, $text <=> $integer, "\n";

$history = $integer;
$history[4] = true;
unset($history[4]);
echo $integer === $history, $integer == $history, "\n";

// The namespaced lookup lets the manifest supply the original NaN bit pattern.
$nan = NAN;
$left = [$nan];
$right = [$nan];
echo $left === $left, $left !== $right, $left <=> $right, "\n";

$pair = [$left, $right];
$i = $argc - 1;
$j = $argc;
echo $pair[$i] == $pair[$i], $pair[$i] != $pair[$j], "\n";

$empty = [];
$emptyHistory = [4 => 'old'];
unset($emptyHistory[4]);
echo $empty === $emptyHistory, "\n";
