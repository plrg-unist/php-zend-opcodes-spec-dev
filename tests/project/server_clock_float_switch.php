<?php
$fraction =& $_SERVER["REQUEST_TIME_FLOAT"];
echo "before|";
switch ($fraction) {
    case 1: case 2: case 3: case 4: case 5: echo "matched"; break;
    default: echo "default";
}
