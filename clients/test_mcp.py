#!/usr/bin/env python3
"""Drive `fastink mcp` over stdio the way an MCP client (Claude Desktop, Cursor) does.

    python3 clients/test_mcp.py --fastink clients/rust/target/release/fastink \
        --endpoint http://127.0.0.1:8793 --url https://example.com
"""

import argparse
import json
import subprocess
import sys


def send(process: subprocess.Popen, message: dict) -> dict:
    process.stdin.write(json.dumps(message) + "\n")
    process.stdin.flush()
    line = process.stdout.readline()
    if not line:
        raise SystemExit("server closed stdout")
    return json.loads(line)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--fastink", default="clients/rust/target/release/fastink")
    parser.add_argument("--endpoint", default="http://127.0.0.1:8793")
    parser.add_argument("--url", default="https://example.com")
    args = parser.parse_args()

    process = subprocess.Popen(
        [args.fastink, "mcp", "--endpoint", args.endpoint],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    init = send(
        process,
        {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "fastink-test", "version": "0.1.0"},
            },
        },
    )
    print("initialize:", json.dumps(init["result"], ensure_ascii=False))
    process.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
    process.stdin.flush()

    tools = send(process, {"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
    names = [tool["name"] for tool in tools["result"]["tools"]]
    print("tools:", names)
    assert "render" in names

    call = send(
        process,
        {
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {"name": "render", "arguments": {"url": args.url}},
        },
    )
    result = call["result"]
    assert result["isError"] is False, result
    text = result["content"][0]["text"]
    print(f"render -> {len(text)} chars of markdown")
    print("-" * 60)
    print(text[:400])
    print("-" * 60)

    missing = send(
        process,
        {
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {"name": "render", "arguments": {}},
        },
    )
    print("missing url:", json.dumps(missing.get("error"), ensure_ascii=False))
    assert missing["error"]["code"] == -32602

    process.stdin.close()
    process.wait(timeout=10)
    print("OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
