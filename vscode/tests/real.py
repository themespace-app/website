#!/usr/bin/env python3
"""The extension in the real VS Code, in a home and on a screen of its own.

    npm run pack && tests/real.py [code|codium]

It uses the home of the hub's benchmark, and needs what that needs.
"""
import json, os, socket, subprocess as sp, sys, time

here = os.path.dirname(os.path.abspath(__file__))
bench = os.path.join(here, "../../rust/themespace-cli/bench/live.py")
source = open(bench).read()
exec(compile(source.rstrip().removesuffix("main()").replace("__file__", repr(bench)), bench, "exec"))

program = (sys.argv[1:] or ["code"])[0]
home = Home("vscode")
try:
    if not can_watch(4):
        raise SystemExit("no watchers left: see fs.inotify.max_user_instances")
    write(home.path + "/a.rs", '// note\nfn main() { let x = "text"; }\n')
    folder = {"code": "Code", "codium": "VSCodium"}[program]
    settings = f"{home.path}/.config/{folder}/User/settings.json"
    write(settings, '{\n  // mine\n  "workbench.startupEditor": "none",\n  "editor.fontSize": 13\n}\n')
    done = sp.run([program, "--install-extension", os.environ.get("VSIX", here + "/../themespace.vsix")], env=home.env, capture_output=True, text=True)
    print(done.stdout.strip().splitlines()[-1:], flush=True)
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        port = free.getsockname()[1]
    home.run([program, *CODE, f"--remote-debugging-port={port}", home.path + "/a.rs"])
    env = {**os.environ, "PORT": str(port), "SETTINGS": settings, "OUT": os.environ.get("OUT", home.path)}
    sys.exit(sp.run(["node", here + "/real.mjs"], env=env, timeout=100).returncode)
finally:
    home.end()
