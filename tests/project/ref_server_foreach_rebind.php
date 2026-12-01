<?php
$server = $_SERVER;
foreach ($server as &$value) {
    $server = ["R"];
    echo $server[0];
    break;
}
