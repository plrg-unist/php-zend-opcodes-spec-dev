<?php
echo count($_GET), count($_POST), count($_COOKIE), count($_FILES),
     gettype($_SERVER), (bool) $_SERVER, "\n";
