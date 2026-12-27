#!/usr/bin/env python3
"""The hub and VS Code together, both real, in a home and on a screen of their own.

    tests/hub.py <the themespace program> [code|codium]

It uses the home of the hub's benchmark, and needs what that needs.
"""
import json, os, shutil, socket, subprocess as sp, sys

here = os.path.dirname(os.path.abspath(__file__))
bench = os.path.join(here, "../../rust/themespace-cli/bench/live.py")
source = open(bench).read()
exec(compile(source.rstrip().removesuffix("main()").replace("__file__", repr(bench)), bench, "exec"))

hub, program = sys.argv[1], (sys.argv[2:] or ["code"])[0]
home = Home("hub")
try:
    if not can_watch(4):
        raise SystemExit("no watchers left: see fs.inotify.max_user_instances")
    write(home.path + "/a.rs", '// note\nfn main() { let x = "text"; }\n')
    folder, app, name = {"code": ("Code", "vscode", "VS Code"), "codium": ("VSCodium", "vscodium", "VSCodium")}[program]
    settings = f"{home.path}/.config/{folder}/User/settings.json"
    write(settings, '{\n  // mine\n  "workbench.startupEditor": "none",\n  "workbench.colorTheme": "Monokai",\n  "editor.fontSize": 13\n}\n')
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        port = free.getsockname()[1]
    home.run([program, *CODE, f"--remote-debugging-port={port}", home.path + "/a.rs"])
    env = {**home.env, **({"LOOK": "1"} if "LOOK" in os.environ else {}), "PORT": str(port), "SETTINGS": settings, "HUB": os.path.abspath(hub), "APP": app, "NAME": name, "PROGRAM": program, "OUT": os.environ.get("OUT", home.path)}
    sys.exit(sp.run([shutil.which("node"), here + "/hub.mjs"], env=env, timeout=100).returncode)
finally:
    home.end()
