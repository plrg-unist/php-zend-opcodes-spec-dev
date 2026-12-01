<?php
$copy = $_SERVER;
$copy["argc"] = 0;
$copy["DOCUMENT_ROOT"] = "x";
echo (int) ($copy == $_SERVER), "B";
echo $copy <=> $_SERVER;
