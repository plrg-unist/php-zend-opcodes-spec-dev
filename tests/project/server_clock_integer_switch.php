<?php
$seconds =& $_SERVER["REQUEST_TIME"];
switch ($seconds) {
    case "x": case "y": echo "matched"; break;
    default: echo "default";
}
