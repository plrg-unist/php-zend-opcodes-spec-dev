<?php
$left = '5x';
$right = 'bad';
echo 'T';
try {
    echo $left / $right;
} catch (TypeError $error) {
    echo 'caught';
}
