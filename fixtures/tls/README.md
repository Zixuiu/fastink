# TLS ClientHello fixtures (real Chrome)

Raw TLS handshake records (ClientHello) captured from real Chrome for Testing
builds. They are the byte-level baseline the Obscura stealth transport
(`crates/obscura-net`, wreq Chrome emulation) is diffed against, so a Chrome
upgrade that changes the ClientHello shows up as a regression instead of
silently drifting.

| fixture | Chrome for Testing | JA4 |
| --- | --- | --- |
| `chrome-145.bin` | 145.0.7632.117 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-146.bin` | 146.0.7680.165 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-147.bin` | 147.0.7727.117 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |

Each `.bin` has a `.json` sidecar with the exact Chrome version, capture
timestamp, JA4, sha256, cipher list, extension order and supported groups.

## How they were captured

`tools/tls_fixtures/capture_chrome_clienthello.py` starts a throwaway TCP
listener on 127.0.0.1, launches the Chrome for Testing binary headless through
Playwright (`chromium.launch(executable_path=...)`), navigates to
`https://localhost:<port>/` and saves the first TLS record the browser sends.
The listener closes the socket right after reading the ClientHello, so the
handshake fails afterwards — the bytes are already on the wire. Each capture
runs three handshakes and asserts the JA4 is stable.

Chrome for Testing packages come from
`https://storage.googleapis.com/chrome-for-testing-public/<version>/linux64/chrome-linux64.zip`.

Regenerate (147 was downloaded for this run; any Chrome for Testing build works):

```sh
CHROME_145=/root/cft/c145/chrome-linux64/chrome \
CHROME_146=/root/cft/c146/chrome-linux64/chrome \
CHROME_147=/root/cft/c147/chrome-linux64/chrome \
tools/tls_fixtures/regenerate.sh
```

or one version at a time:

```sh
python3 tools/tls_fixtures/capture_chrome_clienthello.py \
    --chrome /path/to/chrome-linux64/chrome --major 145 \
    --out fixtures/tls/chrome-145.bin
```

## What is random per connection (and therefore masked in the diff)

Real Chrome (and Obscura's wreq emulation) re-randomise on every handshake:

* the 32-byte `ClientHello.random` and the session id value;
* every GREASE value (cipher, extension, supported group, supported version);
* the `key_share` public keys;
* the ECH GREASE extension payload (`0xfe0d`), including its length;
* the TLS extension order (Chrome shuffles extensions on purpose, so JA3 hash
  changes every connection while JA4 stays stable).

`tools/tls_fixture_diff.py` masks exactly these fields and compares the rest
of the ClientHello byte for byte: cipher order, compression, supported groups
order, signature algorithms, ALPN, supported versions, key_share group order,
extension set, every extension payload, and the extension count. Extension
order is compared as a set because both sides shuffle it; the report still
prints whether the captured order happened to match.

## Running the regression

```sh
# diff obscura-net's own handshake against one fixture
python3 tools/tls_fixture_diff.py --fixture fixtures/tls/chrome-145.bin \
    --obscura-dump <path to clienthello_dump example> --ua "<Chrome 145 UA>"

# 10 profiles x Chrome 145/146/147 acceptance matrix (JA4 + byte diff + hints)
python3 tools/tls_acceptance.py --obscura-dump <clienthello_dump> \
    --profiles 10 --versions 145,146,147
```

The `clienthello_dump` binary is the `crates/obscura-net/examples/clienthello_dump.rs`
example; `rust/obscura-kernel/kernel_patch.py` installs it into an Obscura
source tree (`cargo build --profile release-dist -p obscura-net --features stealth
--example clienthello_dump`).
