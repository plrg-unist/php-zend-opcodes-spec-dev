<?php
function positions($first, &$second, ...$rest) {
    $snapshot = func_get_args();
    $first = 7;
    $second = 8;
    $rest[0] = 9;
    $copy = func_get_args(...[]);
    echo func_num_args(), "/", call_user_func('func_num_args'), " ",
        $snapshot[0], $snapshot[1], $snapshot[2], " ",
        $copy[0], $copy[1], $copy[2], " ",
        func_get_arg(position: 1), func_get_arg(...['position' => 2]), "\n";

    $tail = array_slice(func_get_args(), 2);
    $wrapped = array_slice(func_get_args(), 4294967297);
    echo $tail[0], " ", $wrapped[0], $wrapped[1], " ",
        count(array_slice(func_get_args(), 9)), "\n";

    unset($first);
    echo (int)(func_get_arg(0) === null), (int)(func_get_args()[0] === null), "\n";
}

function defaults($a = 11, $b = 12, ...$rest) {
    echo func_num_args(), "/", count(func_get_args()), "/", count($rest), ":";
    foreach (func_get_args() as $key => $value) {
        echo $key, "=", $value, " ";
    }
    echo "\n";
}

function weakPositions($a, $b) {
    foreach ([null, false, true, 0.75, "1.5", "1"] as $position) {
        echo func_get_arg($position), "\n";
    }
}

$second = 2;
positions(1, $second, 3, extra: 4);
echo $second, "\n";
defaults(b: 22, note: 33);
defaults(note: 44);
defaults();
weakPositions("left", "right");
