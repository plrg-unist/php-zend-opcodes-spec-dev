<?php
$eight = [null, null, null, null, null, null, null, null];
echo $_SERVER <=> $eight, $eight <=> $_SERVER,
     $_SERVER !== ['PHP_SELF' => 1], $_SERVER != ['PHP_SELF' => 1],
     $_SERVER === $_SERVER, "\n";
