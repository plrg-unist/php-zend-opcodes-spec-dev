<?php
$copy = $_SERVER;
$copy["PATH"] = "v";
echo "H";
echo (int) ($copy == $_SERVER);
