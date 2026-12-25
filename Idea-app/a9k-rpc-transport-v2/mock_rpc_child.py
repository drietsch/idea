#!/usr/bin/env python3
"""Tiny fake line-protocol child, authored mechanics only; never IDEA/corpus."""
import json,os,signal,sys,time
mode=sys.argv[1]
if mode=='no_read':time.sleep(2);sys.exit(0)
for line in sys.stdin.buffer:
    q=json.loads(line)
    if mode=='exit7':sys.exit(7)
    if mode=='signal':os.kill(os.getpid(),signal.SIGTERM)
    if mode=='eof0':sys.exit(0)
    if mode=='timeout':time.sleep(2);continue
    if mode=='bad_json':sys.stdout.write('{fake invalid\n');sys.stdout.flush();continue
    if mode=='duplicate':sys.stdout.write('{"ok":true,"ok":true,"result":{}}\n');sys.stdout.flush();continue
    if mode=='stderr_overflow':sys.stderr.write('authored-fake-stderr'*2048);sys.stderr.flush()
    if mode=='refusal_then_exit':v={'ok':False,'error':'authored fake primary refusal'}
    else:v={'ok':True,'result':{'echo':q,'attention':{'scheduler_elapsed_micros':time.monotonic_ns()%1000000,'retained_semantic_field':'authored fake'}}}
    s=json.dumps(v,ensure_ascii=False)+'\n';sys.stdout.write(s)
    if mode=='extra_stdout':sys.stdout.write(s)
    sys.stdout.flush()
if mode=='close_timeout':time.sleep(2)
if mode in ('refusal_then_exit','close7'):sys.exit(7)
