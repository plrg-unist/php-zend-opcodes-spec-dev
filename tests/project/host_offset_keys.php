<?php
$key =& $_SERVER['REQUEST_TIME'];
$empty = [];
$mode = defined('HOST_KEY_TEST_MODE') ? HOST_KEY_TEST_MODE : 'scalar';

if ($mode === 'undefined-key') {
    $container =& $_ENV['HOST_OFFSET_TEST'];
    echo 'lookup|';
    unset($container[$missing]);
    return;
}
if ($mode === 'nonempty') {
    $array = [$argc => 'present'];
    echo 'lookup|', (int) isset($array[$key]);
    return;
}
if ($mode === 'missing-key-warning') {
    echo 'lookup|', $empty[$key];
    return;
}
if ($mode === 'float-key') {
    $fraction =& $_SERVER['REQUEST_TIME_FLOAT'];
    echo 'lookup|', (int) isset($empty[$fraction]);
    return;
}

$integer = $argc;
echo (int) isset($integer[$key]), (int) empty($integer[$key]), '|', $integer[$key] ?? 'missing', "\n";
echo (int) isset($key[$key]), (int) empty($key[$key]), "\n";
echo $undefined[$key] ?? 'missing', "\n";
echo gettype($undefined[$key]), "\n";
echo gettype($integer[$key]), "\n";

echo (int) isset($empty[$key]), (int) empty($empty[$key]), '|', $empty[$key] ?? 'missing', "\n";
echo (int) array_key_exists($key, $empty), "\n";
unset($empty[$key]);
$envKey =& $_ENV['HOST_OFFSET_TEST'];
unset($empty[$envKey]);
echo count($empty), "\n";
$strings = ['name' => 'kept'];
unset($strings[$key]);
echo (int) isset($strings[$key]), '|', $strings[$key] ?? 'missing', '|', $strings['name'], "\n";
unset($integer[$key]);
