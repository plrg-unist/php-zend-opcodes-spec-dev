<?php
function check($i, $j, $k) {
    $nan = NAN;
    $child = [$nan];
    $other = [$nan];
    $graph = [$child, $other, $child];
    $parent = [$child, $nan, [$nan]];
    $same = $parent;

    echo (int) ($graph[$i] === $child),
        (int) ($graph[$j] !== $child),
        (int) ($graph[$k] == $child),
        $parent <=> $same,
        (int) ($same[$i] === $child),
        (int) ($parent[$k] === $same[$k]),
        "\n";
}
check($argc - 1, $argc, $argc + 1);
