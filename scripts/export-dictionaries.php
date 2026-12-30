<?php

// Run with the trusted php-opencc source directory as the only argument.
require $argv[1].'/src/Strategy.php';
require $argv[1].'/src/Dictionary.php';

use Overtrue\PHPOpenCC\Dictionary;

foreach (['s2t','t2s','t2hk','t2jp','t2tw','s2twp','hk2t','tw2t','tw2sp','jp2t'] as $name) {
    $stages = array_values(Dictionary::get($name));
    $data = $stages[$name === 's2twp' ? 1 : 0];
    $output = "# Converted OpenCC data via overtrue/php-opencc fdeb373, Apache-2.0. See NOTICE.\n";
    foreach ($data as $key => $value) {
        if ($key === '' || preg_match('/[\r\n\t]/', $key.$value)) {
            throw new RuntimeException("Invalid TSV entry: $key");
        }
        $output .= "$key\t$value\n";
    }
    $file = __DIR__."/../crates/overtrue-opencc/data/$name.tsv";
    if (file_put_contents($file, $output) !== strlen($output)) {
        throw new RuntimeException("Failed to write $file");
    }
}
