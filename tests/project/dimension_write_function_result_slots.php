<?php
function results($index) {
    $array = [0, 0];
    $first = ($array['1'] = $index);
    $second = ($array[$index] += $index);
    echo $first, $second, $array[1], "\n";
}
results($argc);
