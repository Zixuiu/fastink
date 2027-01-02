# TLS ClientHello fixtures (real Chrome)

Raw TLS handshake records (ClientHello) captured from real Chrome for Testing
builds, one per Chrome major version from 120 to 148. They are the byte-level
baseline the Obscura stealth transport (`crates/obscura-net`, wreq Chrome
emulation) is diffed against, so a Chrome upgrade that changes the
ClientHello shows up as a regression instead of silently drifting.

Chrome 135+ share the ClientHello our `wreq` Chrome132+ presets produce
(`t13d1516h2_8daaf6152771_d8a2da3f94cd`); older majors differ in signature
algorithms / extension set and are recorded as historical baselines.

| fixture | Chrome for Testing | JA4 |
| --- | --- | --- |
| `chrome-120.bin` | Google Chrome for Testing 120.0.6099.109 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-121.bin` | Google Chrome for Testing 121.0.6167.184 | `t13d1517h2_8daaf6152771_b1ff8ab2d16f` |
| `chrome-122.bin` | Google Chrome for Testing 122.0.6261.128 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-123.bin` | Google Chrome for Testing 123.0.6312.122 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-124.bin` | Google Chrome for Testing 124.0.6367.207 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-125.bin` | Google Chrome for Testing 125.0.6422.141 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-126.bin` | Google Chrome for Testing 126.0.6478.182 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-127.bin` | Google Chrome for Testing 127.0.6533.119 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-128.bin` | Google Chrome for Testing 128.0.6613.137 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-129.bin` | Google Chrome for Testing 129.0.6668.100 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-130.bin` | Google Chrome for Testing 130.0.6723.116 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-131.bin` | Google Chrome for Testing 131.0.6778.264 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-132.bin` | Google Chrome for Testing 132.0.6834.159 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-133.bin` | Google Chrome for Testing 133.0.6943.141 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-134.bin` | Google Chrome for Testing 134.0.6998.165 | `t13d1516h2_8daaf6152771_02713d6af862` |
| `chrome-135.bin` | Google Chrome for Testing 135.0.7049.114 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-136.bin` | Google Chrome for Testing 136.0.7103.113 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-137.bin` | Google Chrome for Testing 137.0.7151.119 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-138.bin` | Google Chrome for Testing 138.0.7204.183 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-139.bin` | Google Chrome for Testing 139.0.7258.154 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-140.bin` | Google Chrome for Testing 140.0.7339.207 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-141.bin` | Google Chrome for Testing 141.0.7390.122 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-142.bin` | Google Chrome for Testing 142.0.7444.175 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-143.bin` | Google Chrome for Testing 143.0.7499.192 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-144.bin` | Google Chrome for Testing 144.0.7559.133 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-145.bin` | Google Chrome for Testing 145.0.7632.117 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-146.bin` | Google Chrome for Testing 146.0.7680.165 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-147.bin` | Google Chrome for Testing 147.0.7727.117 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |
| `chrome-148.bin` | Google Chrome for Testing 148.0.7778.178 | `t13d1516h2_8daaf6152771_d8a2da3f94cd` |

Each `.bin` has a `.json` sidecar with the exact Chrome version, capture
timestamp, JA4 (plus every JA4 variant observed when an old build emits more
than one), sha256, cipher list, extension order and supported groups.

## How they were captured

`tools/tls_fixtures/capture_chrome_clienthello.py` starts a throwaway TCP
listener on 127.0.0.1, launches the Chrome for Testing binary headless through
Playwright (`chromium.launch(executable_path=...)`), navigates to
`https://localhost:<port>/` and saves the first TLS record the browser sends.
The listener closes the socket right after reading the ClientHello, so the
handshake fails afterwards - the bytes are already on the wire. Each capture
runs three handshakes and asserts the JA4 is stable; for Chrome < 135 the
capture runs with `--allow-unstable`, keeps the majority JA4 and records every
observed variant in the sidecar.

Chrome for Testing packages come from
`https://storage.googleapis.com/chrome-for-testing-public/<version>/linux64/chrome-linux64.zip`
(`https://cdn.npmmirror.com/binaries/chrome-for-testing/<version>/linux64/chrome-linux64.zip`
serves the same bytes from a mirror when the Google bucket is geo-blocked).

Regenerate every major (120-148) with:

```sh
for m in $(seq 120 148); do export CHROME_$m=/root/cft/c$m/chrome-linux64/chrome; done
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

# every fixture at once
python3 tools/tls_fixture_diff.py --all-fixtures --obscura-dump <clienthello_dump>

# 10 profiles x Chrome 143-148 acceptance matrix (JA4 + byte diff + hints)
python3 tools/tls_acceptance.py --obscura-dump <clienthello_dump> \
    --profiles 10 --versions 143,144,145,146,147,148
```

The `clienthello_dump` binary is the `crates/obscura-net/examples/clienthello_dump.rs`
example; `rust/obscura-kernel/kernel_patch.py` installs it into an Obscura
source tree (`cargo build --profile release-dist -p obscura-net --features stealth
--example clienthello_dump`).
