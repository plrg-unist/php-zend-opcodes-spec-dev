<?php
$key = (string) $argc;
$value = "initial";
$array = ["1" => "old", $key => &$value, "01" => "padded"];
$array[] = "tail";
$value = "updated";
["1" => $fromLiteral, $key => $fromVariable, "01" => $padded] = $array;
echo count($array), ":", $fromLiteral, ":", $fromVariable, ":", $padded, ":", $array[2], "\n";
unset($array[$key]);
echo (int) isset($array[1]), ":", $array["01"], "\n";

$server = $_SERVER;
unset($server[1]);
echo $server["1"] ?? "absent", "\n";
