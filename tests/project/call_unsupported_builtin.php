<?php
function tap($value) { echo "tap"; return $value; }
echo "start|";
if (defined('CALL_BUILTIN_INPUT')) {
    $value = 'binary';
    switch (CALL_BUILTIN_INPUT) {
        case 'named': printf(extra: $value); break;
        case 'dimension': printf(extra: $value[0]); break;
        case 'required-ref': sort(1); break;
    }
} else {
    bin2hex(tap('binary'));
}
echo "|after";
