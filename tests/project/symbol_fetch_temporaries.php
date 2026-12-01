<?php
function changeGlobal($names) {
    global ${$names[0]};
    $a = "changed";
}

$names = ["a", "this", "absent"];
unset(${$names[2]}[0]);
echo (int) isset(${$names[2]}), ":";

$name = "a";
$a = [&$name];
unset($name);
$copy = ${$names[0]} ?? [];
$copy[0] .= "!";
echo $copy[0] === "a!" ? $a[0] : "wrong", ":";

$alias = &$a[0];
$copy = ${$names[1]} ?? $a;
$copy[0] = "changed";
echo $a[0], ":";

$a = "before";
changeGlobal($names);
echo $a, ":";
unset(${$names[0]});
echo (int) isset($a), "\n";
