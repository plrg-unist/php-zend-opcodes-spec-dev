<?php
function missing($x = DEFAULT_UNDEFINED) { echo $x; }
function bad(int $x = DEFAULT_TEXT) { echo $x; }
function typed(int $x = DEFAULT_NUMBER) { echo gettype($x), ":", $x, "|"; }

const DEFAULT_TEXT = "not a number";
const DEFAULT_NUMBER = "84";
typed();
typed(5);
if (defined("CALL_DEFAULT_MISSING")) { missing(); } else { bad(); }
