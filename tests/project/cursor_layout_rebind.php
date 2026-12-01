<?php
foreach (['y', 'h', 'x'] as $rebindAt) {
    $array = [
        'a' => true, 'b' => true, 'c' => true, 'd' => true,
        'e' => true, 'f' => true, 'g' => true, 'h' => true,
    ];
    unset($array['b'], $array['d']);
    $array['x'] = 9;
    $array['y'] = 10;

    $rebound = false;
    foreach ($array as $key => &$value) {
        if ($rebound) {
            echo $key;
        } elseif ($key === $rebindAt) {
            $copy = $array;
            unset($copy['a']);
            $array = $copy;
            unset($copy);
            $rebound = true;
        }
    }
    unset($value);
    echo '|';
}

$array = ['start' => 1, 'stale' => 2];
foreach ($array as $key => &$value) {
    if ($key === 'start') {
        $array = [];
    } else {
        echo $key;
    }
}
echo "\n";
