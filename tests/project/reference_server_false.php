<?php
$copy = $_SERVER;
$alias =& $copy;
$keys = [
    'PHP_SELF', 'SCRIPT_NAME', 'SCRIPT_FILENAME', 'PATH_TRANSLATED',
    'DOCUMENT_ROOT', 'argc', 'argv', 'REQUEST_TIME', 'REQUEST_TIME_FLOAT',
];
$index = 0;
do {
    unset($alias[$keys[$index]]);
    ++$index;
} while ($index < count($keys));
echo '|';
echo $copy == false;
return 9;
