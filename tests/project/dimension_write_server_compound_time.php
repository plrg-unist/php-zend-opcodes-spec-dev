<?php $copy = $_SERVER; echo 'T';
$copy['REQUEST_TIME'] .= $r;
echo $copy['REQUEST_TIME'] === (string) $_SERVER['REQUEST_TIME'];
