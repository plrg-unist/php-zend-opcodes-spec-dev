<?php
$array = [...[]];
foreach ($array as $value) {
    echo '!';
}
$array[] = 'old';
unset($array[0]);
$array['key'] = 'value';
foreach ($array as $key => $value) {
    echo $key, '=', $value, "\n";
}
