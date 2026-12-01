<?php
echo 'C';
$path = $argv[0];
$known = [
    'PHP_SELF' => $path,
    'SCRIPT_NAME' => $path,
    'SCRIPT_FILENAME' => $path,
    'PATH_TRANSLATED' => $path,
    'DOCUMENT_ROOT' => '',
    'argc' => 1,
    'argv' => $argv,
    'REQUEST_TIME' => 0,
    'REQUEST_TIME_FLOAT' => 0.0,
];
echo $_SERVER == $known ? 'equal' : 'different';
