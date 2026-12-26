<?php
// Records what (string) $stream gives or throws, for the Rust test
// stream_test.rs.
//
//   php oracle/recorders/stream_to_string.php > crates/psr7/tests/data/stream_to_string.json
//
// The classes are autoloaded from upstream/ (psr/http-message 2.0, 402d35bc,
// cloned to upstream/psr/http-message).

use Nyholm\Psr7\Stream;

spl_autoload_register(function (string $name): void {
    foreach (['Nyholm\\Psr7\\' => 'nyholm/psr7/src/', 'Psr\\Http\\Message\\' => 'psr/http-message/src/'] as $prefix => $dir) {
        if (str_starts_with($name, $prefix)) {
            require __DIR__ . '/../../upstream/' . $dir . str_replace('\\', '/', substr($name, strlen($prefix))) . '.php';
        }
    }
});

$cases = [
    'open' => fn () => Stream::create('body'),
    'detached' => function () {
        $stream = Stream::create('body');
        $stream->detach();

        return $stream;
    },
    'closed' => function () {
        $stream = Stream::create('body');
        $stream->close();

        return $stream;
    },
    'write only' => fn () => Stream::create(fopen(sys_get_temp_dir() . '/stream-to-string', 'w')),
];

$results = [];
foreach ($cases as $name => $make) {
    $stream = $make();
    try {
        $results[$name] = ['string' => (string) $stream];
    } catch (\Throwable $e) {
        $results[$name] = ['class' => get_class($e), 'message' => $e->getMessage(), 'code' => $e->getCode()];
    }
}
echo json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
