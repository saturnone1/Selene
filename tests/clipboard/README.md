# Text clipboard tests

On Linux, build with Qt 6, SDL2, OpenSSL development packages, qmake and a C++17 compiler:

```sh
mkdir -p build/clipboard-tests
cd build/clipboard-tests
qmake6 ../../tests/clipboard/clipboard.pro
make -j2
./clipboard-tests
```

The suite creates temporary identity settings and certificates. It uses SDL's
dummy video driver and a local TLS server; it does not connect to configured hosts
or read the user's clipboard or pairing state. The `openssl` executable is needed
to generate test credentials.

Coverage includes Unicode/newlines, two-way copies, echo prevention, session
handoffs, concurrent local copies, paste ordering, inactive panes, older servers,
size limits, certificate pinning and cancellation during shutdown.
