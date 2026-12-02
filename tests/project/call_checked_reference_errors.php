<?php
function checkedReference($key) {
    if (!defined('CALL_REF_MODE')) {
        change(value: [1, 2][$key]);
    } elseif (CALL_REF_MODE === 'string-offset') {
        $text = 'abc';
        change(value: $text[$key]);
    } else {
        change(value: ([1, 2] + [$key => 3])[$key]);
    }
}
function change(&$value) { $value = 9; }
checkedReference($argc);
