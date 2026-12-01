<?php
$copy = $_SERVER;
$keys = [
    'PHP_SELF', 'SCRIPT_NAME', 'SCRIPT_FILENAME', 'PATH_TRANSLATED',
    'DOCUMENT_ROOT', 'argc', 'argv', 'REQUEST_TIME', 'REQUEST_TIME_FLOAT',
];
$index = 0;
do {
    unset($copy[$keys[$index]]);
    ++$index;
} while ($index < count($keys));
echo '|';
echo !($copy xor $copy), ($copy xor 0);
