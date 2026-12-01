<?php
function hasMarker() { return defined('FixtureMarker'); }

echo (int) hasMarker(), '|';
const FixtureLeft = 11;
const FixtureRight = 22;
echo FixtureLeft, '|', FixtureRight, '|', FixtureRight, '|', (int) hasMarker(), '|';
const FixtureMarker = false;
echo (int) hasMarker(), '|', (int) defined('fixturemarker'), "\n";
