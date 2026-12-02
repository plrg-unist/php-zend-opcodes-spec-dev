<?php
function add($x) {
    if (!is_int($x) || $x < 3 || $x > 3) {
        return 0;
    }
    $y = count(['a', 'b', 'c', 'd']);
    echo "A\x00\xff";
    echo $x + $y;
    return 3;
}
add(3);
