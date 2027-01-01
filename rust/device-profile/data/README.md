# Static distribution data

`browserforge.json.gz` — BrowserForge 2.0.1 Bayesian fingerprint network
(`browserforge-network/1`, the same data Camoufox uses), trimmed to the nodes
`DeviceProfile` consumes by `../tools/convert_browserforge.py`, including the
Camoufox WebGL parameter sampling table for every GPU entry.

Regenerate from an installed BrowserForge:

```sh
python3 tools/convert_browserforge.py \
  /usr/local/lib/python3.13/dist-packages/browserforge/data/fingerprint.json.gz \
  data/browserforge.json && gzip -9 -n -c data/browserforge.json > data/browserforge.json.gz
```
