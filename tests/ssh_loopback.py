"""Exercise private remote transport with disposable keys, Chrome and a loopback SSH server.
Run from the project root after cargo build --locked --bins and npm ci.
"""

import asyncio
import json
import os
import struct
import subprocess as sp
import tempfile
import tomllib
from pathlib import Path

import asyncssh


async def main():
    with tempfile.TemporaryDirectory(dir="/tmp") as d:
        root = Path(d)
        env = {**os.environ, "CAMOUFOX_APP_HOME": d}
        host = asyncssh.generate_private_key("ssh-ed25519")
        client = asyncssh.generate_private_key("ssh-ed25519")
        client.write_private_key(root / "identity")
        (root / "identity").chmod(0o600)
        client.write_public_key(root / "authorized")

        async def handle(proc):
            if proc.command not in [
                "camoufox-server --remote-stdio",
                "camoufox-server --cli-json",
            ]:
                proc.exit(1)
                return
            child = await asyncio.create_subprocess_exec(
                "target/debug/camoufox-server",
                proc.command.split()[1],
                env=env,
                stdin=sp.PIPE,
                stdout=sp.PIPE,
            )

            async def input():
                while b := await proc.stdin.read(65536):
                    child.stdin.write(b)
                    await child.stdin.drain()
                child.stdin.close()

            task = asyncio.create_task(input())
            while b := await child.stdout.read(65536):
                proc.stdout.write(b)
                await proc.stdout.drain()
            proc.exit(await child.wait())
            task.cancel()

        server = await asyncssh.listen(
            "127.0.0.1",
            0,
            server_host_keys=[host],
            authorized_client_keys=str(root / "authorized"),
            encoding=None,
            process_factory=handle,
        )
        port = server.get_port()
        (root / "known").write_bytes(
            f"[127.0.0.1]:{port} ".encode() + host.export_public_key()
        )
        (root / "config").write_text(
            f"Host lab\n HostName 127.0.0.1\n Port {port}\n IdentityFile {root}/identity\n IdentitiesOnly yes\n UserKnownHostsFile {root}/known\n"
        )

        async def run(mode, request=None):
            client = await asyncio.create_subprocess_exec(
                "/usr/bin/ssh",
                "-F",
                str(root / "config"),
                "-T",
                "-a",
                "-x",
                "-oBatchMode=yes",
                "-oClearAllForwardings=yes",
                "-oStrictHostKeyChecking=yes",
                "-oConnectTimeout=7",
                "-oServerAliveInterval=10",
                "-oServerAliveCountMax=2",
                "--",
                "lab",
                "camoufox-server",
                mode,
                stdin=sp.PIPE,
                stdout=sp.PIPE,
            )
            if mode == "--cli-json":
                data, _ = await client.communicate(json.dumps(request).encode())
                assert client.returncode == 0
                return json.loads(data)
            events = []

            async def call(req):
                buf = json.dumps([1, req]).encode()
                client.stdin.write(struct.pack(">I", len(buf)) + buf)
                while True:
                    n = struct.unpack(">I", await client.stdout.readexactly(4))[0]
                    msg = json.loads(await client.stdout.readexactly(n))
                    if "Agent" in msg:
                        events.append(msg["Agent"])
                    if "Data" in msg:
                        return msg["Data"][1]
                    if "Failure" in msg:
                        raise RuntimeError(msg)
                    if "Jpeg" in msg:
                        _, meta, size = msg["Jpeg"]
                        b = await client.stdout.readexactly(size)
                        assert b[:2] == bytes.fromhex("ffd8") and b[
                            -2:
                        ] == bytes.fromhex("ffd9")
                        return meta

            assert (
                await call("Hello")
                == tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
            )
            profile = (await call("Load"))["profiles"][-1]
            assert profile["name"] == "Remote QA"
            await call({"Start": profile})
            try:
                tab = (await run("--cli-json", ["agent", profile["id"], "new"]))["tab"]
                moved = await run(
                    "--cli-json",
                    [
                        "agent",
                        profile["id"],
                        tab,
                        "Luna",
                        "ff9988",
                        "move",
                        "100",
                        "60",
                    ],
                )
                assert moved["ok"] and moved["tab"] == tab
                await call({"Thumbnail": [profile, tab, True]})
                assert (
                    len(events) == 1
                    and events[0]["name"] == "Luna"
                    and events[0]["tab"] == tab
                )
                assert events[0]["color"] == 0xFF9988 and events[0]["point"]
                print("SSH + Chrome + agent_new + move + color + JPEG thumbnail OK")
            finally:
                await call({"Stop": profile})
            client.stdin.close()
            await client.wait()

        r = await run(
            "--cli-json",
            ["profile", "create", "--name", "Remote QA", "--engine", "chrome"],
        )
        assert r["profile"]["name"] == "Remote QA"
        await run("--remote-stdio")
        server.close()
        await server.wait_closed()
        print("SSH loopback: strict host + auth + JSON CLI + framed Hello/Load OK")


if __name__ == "__main__":
    asyncio.run(asyncio.wait_for(main(), 45))
