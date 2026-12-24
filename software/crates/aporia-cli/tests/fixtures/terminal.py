"""Run a command in a pseudo-terminal and answer it.

terminal.py 'EXPECT=>SEND' ... -- COMMAND ARG...

Waits for each EXPECT in what the command prints after the previous answer, then types SEND. An empty SEND
hangs up. Prints everything the terminal showed and exits as the command did (99 if it had to be stopped).
"""

import os
import pty
import select
import signal
import sys
import time

split = sys.argv.index("--")
script = [step.split("=>", 1) for step in sys.argv[1:split]]
command = sys.argv[split + 1 :]
pid, terminal = pty.fork()
if pid == 0:
    os.execvp(command[0], command)

shown, seen, deadline = b"", 0, time.time() + 60
while time.time() < deadline:
    if select.select([terminal], [], [], 0.05)[0]:
        try:
            data = os.read(terminal, 65536)
        except OSError:  # Linux reports the end of the other side this way
            break
        if not data:
            break
        shown += data
    if script and script[0][0].encode() in shown[seen:]:
        seen = len(shown)
        keys = script.pop(0)[1]
        os.write(terminal, (keys + "\n").encode() if keys else b"\x04")
else:
    os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    sys.stdout.write(shown.decode(errors="replace"))
    sys.exit(99)

_, status = os.waitpid(pid, 0)
sys.stdout.write(shown.decode(errors="replace").replace("\r\n", "\n"))
sys.exit(os.waitstatus_to_exitcode(status) if not script else 98)
