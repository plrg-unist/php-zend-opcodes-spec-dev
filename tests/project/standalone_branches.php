<?php
function branches($n, $runAddition) {
    // The range check and folded count give the optimized ADD two literal sevens.
    if (!is_int($n) || $n < 7 || $n > 7) {
        return;
    }
    $other = count([1, 2, 3, 4, 5, 6, 7]);
    if (true) {
        do {
            echo 'A';
            if ($runAddition) {
                echo $n + $other;
            }
            echo 'B';
        } while (false);
    } else {
        echo 'wrong';
    }
    echo "\0\xff";
    return 7;
    echo 'wrong';
}

return branches(7, $argc > 1);
