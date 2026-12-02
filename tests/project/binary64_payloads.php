<?php
// Keep the expression nested so OPcache puts the two doubles in the literal pool.
echo bin2hex(pack('E*', ...array_combine(
    [7, -2],
    unpack('E*', "\xff\xf8\0\0\0\0\0\x42\x80\0\0\0\0\0\0\0")
)) . "\x00\xff"), "\n";

$listing = ini_get('zend_opcodes.output');
if ($listing && getenv('ZEND_OPCODES_TEST_PROFILE') === 'default-optimized') {
    $literal = '/^  lit\[\d+\] = array[^\n]*7 => float\(nan:0xfff8000000000042\), -2 => float\(-0\)/m';
    if (preg_match($literal, file_get_contents($listing)) !== 1) {
        echo "Missing binary64 array literal\n";
    }
}
