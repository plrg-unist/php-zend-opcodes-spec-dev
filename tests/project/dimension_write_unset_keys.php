<?php
$name = $argc === 1 ? 'absent' : 'other';
$local = [$missing => 'local'];
$computed = [$$name => 'computed'];
echo $local[''], '|', $computed[''], "\n";
unset($local[$missing]);
echo count($local), "\n";
unset($computed[[]]);
