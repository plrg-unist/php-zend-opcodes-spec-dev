<?php
function copyValue($value) {
    return $value;
}

$original = [41];
echo ++copyValue($original)[0], '|', $original[0], "\n";
$original = [41];
echo $original[0]++, '|', $original[0], "\n";
