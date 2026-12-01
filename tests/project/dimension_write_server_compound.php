<?php
$copy = $_SERVER;
echo ($copy['argc'] += 4), $copy['argc'], $_SERVER['argc'];
echo ($copy['x.y'] += 8), $copy['x.y'];
