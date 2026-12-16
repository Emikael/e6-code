# ENG-456 experiment E9, the core's part: make an anonymous pipe, write a fake token into it, close the
# write end, and start one program with the read end as fd 3 and no other inherited fd; start another
# program (a stand-in for an agent) at the same time without it.
# Usage: python3 -I experiment-e9-core.py <token> <with-fd-3 command...> -- <without command...>
import os, subprocess, sys
args = sys.argv[1:]
token, rest = args[0], args[1:]
i = rest.index("--")
with_fd, without_fd = rest[:i], rest[i + 1:]
r, w = os.pipe()
os.write(w, token.encode())
os.close(w)
if r != 3:
    os.dup2(r, 3)
    os.close(r)
os.set_inheritable(3, True)
spy = subprocess.Popen(without_fd, close_fds=True)
run = subprocess.Popen(with_fd, pass_fds=(3,), close_fds=True)
os.close(3)
run.wait(); spy.wait()
print(f"core: run exit {run.returncode}, other program exit {spy.returncode}", flush=True)
