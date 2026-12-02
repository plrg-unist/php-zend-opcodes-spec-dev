<?php
function showType(mixed $value) {
    echo gettype($value), "\n";
}

showType(null);
showType($argc);
showType([]);
showType();
