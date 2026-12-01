<?php
$source = ['A', 'B', 'C'];
$copy = $source;
unset($copy[0], $copy[2]);
echo $source[0], $copy[1];

$array = ['A', 'B'];
unset($array[9]);
echo count($array);

$source = ['A', 'B'];
$copy = $source;
unset($copy[0]);
echo $copy[1], $source[0], "\n";
