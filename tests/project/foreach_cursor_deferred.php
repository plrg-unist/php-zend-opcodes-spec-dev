<?php
const NAME = 12;
$replacement = [
    'a' => [NAME], 'b' => true, 'c' => true, 'd' => true,
    'e' => true, 'f' => true, 'g' => true, 'h' => true,
];
unset($replacement['b'], $replacement['d']);
$replacement['x'] = true;
$replacement['y'] = true;

$array = [0];
$first = true;
foreach ($array as $key => &$value) {
    if ($first) {
        $first = false;
        $array = $replacement;
        unset($replacement);
        continue;
    }
    echo $key;
}
echo "\n";
