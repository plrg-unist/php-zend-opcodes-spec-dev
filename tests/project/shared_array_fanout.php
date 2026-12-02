<?php
function emitCount($graph) {
    echo count($graph);
}

function fanout($left, $right) {
    // Writing out the levels lets OPcache fold the graph into a shared array literal.
    $level0 = [NAN];
    $level1 = [$level0, $level0];
    $level2 = [$level1, $level1];
    $level3 = [$level2, $level2];
    $level4 = [$level3, $level3];
    $level5 = [$level4, $level4];
    $level6 = [$level5, $level5];
    $level7 = [$level6, $level6];
    $level8 = [$level7, $level7];
    $level9 = [$level8, $level8];
    $level10 = [$level9, $level9];
    $level11 = [$level10, $level10];
    $level12 = [$level11, $level11];
    $level13 = [$level12, $level12];
    $level14 = [$level13, $level13];
    $level15 = [$level14, $level14];
    $level16 = [$level15, $level15];
    $level17 = [$level16, $level16];
    $level18 = [$level17, $level17];
    emitCount($level18);
    echo $level18[$left] === $level18[$right], "\n";
}

fanout($argc - 1, $argc);
