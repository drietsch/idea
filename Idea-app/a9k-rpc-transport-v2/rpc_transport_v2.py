#!/usr/bin/env python3
"""NEW authored-only transport investigation variant. Frozen A9k files unchanged.
One live child per manager, full writes/one reply, exact exit diagnostics,
primary and cleanup retained separately. No independent execution or retry.
"""
import collections, hashlib, json, os, pathlib, resource, selectors, signal, subprocess, time
P=pathlib.Path
MAX_REQUEST=4*1024*1024+1; MAX_REPLY=8*1024*1024; STDERR_CAPTURE=4096; STDERR_CAP=1024*1024; MIN_AVAILABLE_KIB=3*1024*1024

def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def sha(b):return hashlib.sha256(b).hexdigest()
def exc_record(e,stage=None):
    out={'type':type(e).__name__,'message':str(e),'stage':stage}
    if isinstance(e,TransportFault):out.update(code=e.code,stage=e.stage,detail=e.detail)
    if isinstance(e,OSError):out['errno']=e.errno
    return out
class TransportFault(RuntimeError):
    def __init__(self,code,stage,detail=None):
        self.code=code;self.stage=stage;self.detail=detail
        super().__init__(f'{stage}:{code}' + (': '+str(detail) if detail is not None else ''))

def mem_available():
    try:
        for l in P('/proc/meminfo').read_text().splitlines():
            if l.startswith('MemAvailable:'):return int(l.split()[1])
    except (OSError,ValueError,IndexError):pass
    return None

def pid_rss(pid):
    try:
        for l in (P('/proc')/str(pid)/'status').read_text().splitlines():
            if l.startswith('VmRSS:'):return int(l.split()[1])
    except (OSError,ValueError,IndexError):pass
    return None

def os_resource_snapshot():
    vals={}
    try:
        for l in P('/proc/meminfo').read_text().splitlines():
            k=l.split(':',1)[0]
            if k in ('MemTotal','MemAvailable','SwapTotal','SwapFree'):vals[k+'_kib']=int(l.split()[1])
    except (OSError,ValueError,IndexError):pass
    cg={}
    for key in ('memory.current','memory.max','memory.peak','memory.events'):
        try:cg[key]=(P('/sys/fs/cgroup')/key).read_text().strip()
        except OSError:cg[key]=None
    return {'host':vals or None,'cgroup':cg}

def status_tuple(rc):
    name=None
    if rc is not None and rc<0:
        try:name=signal.Signals(-rc).name
        except ValueError:pass
    return {'returncode':rc,'signal':-rc if rc is not None and rc<0 else None,'signal_name':name}

def strict_json(data):
    def pairs(xs):
        d={}
        for k,v in xs:
            if k in d:raise ValueError('duplicate JSON key')
            d[k]=v
        return d
    def invalid(x):raise ValueError('nonfinite JSON constant')
    return json.loads(data,object_pairs_hook=pairs,parse_constant=invalid)

def semantic_receipt_digest(out):
    # The only excluded receipt field is a documented operational duration.
    # All other result data, including proof/witness/span, remain byte-hashed.
    if isinstance(out,dict) and isinstance(out.get('attention'),dict) and 'scheduler_elapsed_micros' in out['attention']:
        out=dict(out);out['attention']=dict(out['attention']);out['attention'].pop('scheduler_elapsed_micros')
    return sha(canon(out))

class Child:
    def __init__(self,cmd,phase,timeout=120,close_timeout=10,stderr_cap=STDERR_CAP,stderr_capture=STDERR_CAPTURE):
        self.phase=phase;self.timeout=timeout;self.close_timeout=close_timeout;self.stderr_cap=stderr_cap;self.stderr_capture=stderr_capture
        self.start=time.monotonic();self.p=subprocess.Popen([str(x) for x in cmd],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,bufsize=0)
        self.sel=selectors.DefaultSelector();self.out=bytearray();self.err_prefix=bytearray();self.err_count=0;self.err_hash=hashlib.sha256();self.stdout_eof=False;self.stderr_eof=False;self.in_registered=False;self.closed=False;self.calls=0
        self.host_min=None;self.child_peak=None;self.last_sample=0.;self.events=[];self.close_evidence=None
        try:
            for f in (self.p.stdin,self.p.stdout,self.p.stderr):os.set_blocking(f.fileno(),False)
            self.sel.register(self.p.stdout,selectors.EVENT_READ,'stdout');self.sel.register(self.p.stderr,selectors.EVENT_READ,'stderr');self.sample(force=True)
        except BaseException as q:
            cleanup=[]
            try:
                if self.p.poll()is None:self.p.kill()
                rc=self.p.wait(timeout=2);cleanup.append(status_tuple(rc))
            except BaseException as z:cleanup.append(exc_record(z,'spawn_cleanup'))
            for f in (self.p.stdin,self.p.stdout,self.p.stderr):
                try:f.close()
                except BaseException as z:cleanup.append(exc_record(z,'spawn_cleanup'))
            self.sel.close();raise TransportFault('child_setup_failure','spawn',{'primary':exc_record(q,'spawn'),'cleanup':cleanup})from q
    def sample(self,force=False):
        t=time.monotonic()
        if not force and t-self.last_sample<.25:return
        self.last_sample=t
        v=mem_available();r=pid_rss(self.p.pid)
        if v is not None:self.host_min=v if self.host_min is None else min(self.host_min,v)
        if r is not None:self.child_peak=r if self.child_peak is None else max(self.child_peak,r)
    def unreg(self,f):
        try:self.sel.unregister(f)
        except(KeyError,ValueError):pass
    def _read(self,f,kind,stage,strict=True):
        try:b=os.read(f.fileno(),65536)
        except BlockingIOError:return
        except OSError as e:raise TransportFault(kind+'_read_error',stage,exc_record(e,stage))from e
        if not b:
            self.unreg(f)
            if kind=='stdout':self.stdout_eof=True
            else:self.stderr_eof=True
            return
        if kind=='stderr':
            self.err_count+=len(b);self.err_hash.update(b);left=self.stderr_capture-len(self.err_prefix)
            if left>0:self.err_prefix.extend(b[:left])
            if strict and self.err_count>self.stderr_cap:raise TransportFault('stderr_cap',stage,{'bytes':self.err_count,'limit':self.stderr_cap})
        else:
            # In cleanup only retain up to cap, while draining. Unexpected
            # bytes remain a terminal cleanup failure; never accepted reply.
            if strict and len(self.out)+len(b)>MAX_REPLY:raise TransportFault('response_cap',stage,{'limit':MAX_REPLY})
            if len(self.out)<MAX_REPLY+1:self.out.extend(b[:MAX_REPLY+1-len(self.out)])
    def call(self,op,kwargs):
        stage='request';t=time.monotonic();deadline=t+self.timeout;self.calls+=1
        req=canon(dict(op=op,**kwargs))+b'\n'
        e={'ordinal':self.calls,'op':op,'request_sha256':sha(req),'request_bytes':len(req),'precall':status_tuple(self.p.poll()),'sent_bytes':0};self.events.append(e)
        try:
            if self.closed or self.p.poll() is not None:raise TransportFault('premature_exit',stage,status_tuple(self.p.poll()))
            if self.out:raise TransportFault('unsolicited_stdout',stage,{'bytes':len(self.out)})
            if len(req)>MAX_REQUEST:raise TransportFault('request_cap',stage,{'bytes':len(req)})
            self.sel.register(self.p.stdin,selectors.EVENT_WRITE,'stdin');self.in_registered=True;pos=0
            while True:
                self.sample();left=deadline-time.monotonic()
                if left<=0:raise TransportFault('request_timeout',stage,{'sent_bytes':pos,'stdout_bytes':len(self.out)})
                if pos==len(req) and b'\n' in self.out:
                    line,extra=bytes(self.out).split(b'\n',1)
                    if extra:raise TransportFault('unexpected_stdout_after_reply',stage,{'extra_bytes':len(extra)})
                    self.out.clear()
                    try:v=strict_json(line)
                    except Exception as q:raise TransportFault('malformed_json',stage,{'line_sha256':sha(line),'message':str(q)})from q
                    if not isinstance(v,dict) or v.get('ok')is not True or 'result'not in v:
                        err=v.get('error')if isinstance(v,dict)else None
                        raise TransportFault('rpc_refusal_or_envelope',stage,{'error':err,'reply_sha256':sha(line)})
                    # Server is a persistent line protocol until explicit EOF.
                    if self.p.poll() is not None:raise TransportFault('premature_exit_after_reply',stage,status_tuple(self.p.poll()))
                    result=v['result'];dt=time.monotonic()-t;e.update(response_bytes=len(line),response_sha256=sha(line),semantic_sha256=semantic_receipt_digest(result),elapsed_seconds=dt,postreply=status_tuple(self.p.poll()),status='ok');self.sample(force=True);return result,dt,len(line)
                if self.stdout_eof:raise TransportFault('terminal_stdout_eof',stage,status_tuple(self.p.poll()))
                if self.p.poll()is not None and self.stdout_eof:raise TransportFault('premature_exit',stage,status_tuple(self.p.poll()))
                for key,mask in self.sel.select(min(left,.25)):
                    if key.data=='stdin':
                        try:n=os.write(key.fileobj.fileno(),req[pos:])
                        except BlockingIOError:continue
                        except OSError as q:raise TransportFault('stdin_write_error',stage,{'sent_bytes':pos,'error':exc_record(q,stage),'status':status_tuple(self.p.poll())})from q
                        if n<=0:raise TransportFault('short_zero_write',stage,{'sent_bytes':pos})
                        pos+=n;e['sent_bytes']=pos
                        if pos==len(req):self.unreg(self.p.stdin);self.in_registered=False
                    else:self._read(key.fileobj,key.data,stage)
                if b'\n'in self.out and pos<len(req):raise TransportFault('reply_before_complete_write',stage,{'sent_bytes':pos,'request_bytes':len(req)})
        except BaseException as q:
            e.update(status='failed',primary=exc_record(q,stage),elapsed_seconds=time.monotonic()-t,postfailure=status_tuple(self.p.poll()));raise
        finally:
            if self.in_registered:self.unreg(self.p.stdin);self.in_registered=False
    def close(self):
        if self.close_evidence is not None:return self.close_evidence
        begin=time.monotonic();deadline=begin+self.close_timeout;errors=[];pre=self.p.poll();kill_sent=False;timed_out=False
        def err(code,detail=None):errors.append({'code':code,'stage':'cleanup','detail':detail})
        if pre is not None:err('preclosed_child',status_tuple(pre))
        try:
            self.unreg(self.p.stdin);self.p.stdin.close()
        except BaseException as q:err('stdin_close',exc_record(q,'cleanup'))
        try:
            while self.p.poll() is None or self.sel.get_map():
                self.sample();left=deadline-time.monotonic()
                if left<=0:
                    timed_out=True;err('close_timeout',{'timeout_seconds':self.close_timeout,'status':status_tuple(self.p.poll())});break
                if not self.sel.get_map():time.sleep(min(left,.05));continue
                for key,mask in self.sel.select(min(left,.25)):
                    try:self._read(key.fileobj,key.data,'cleanup',strict=False)
                    except BaseException as q:err('cleanup_pipe_read',exc_record(q,'cleanup'));self.unreg(key.fileobj)
        except BaseException as q:err('cleanup_drain',exc_record(q,'cleanup'))
        if self.p.poll()is None:
            try:self.p.kill();kill_sent=True
            except BaseException as q:err('cleanup_kill',exc_record(q,'cleanup'))
        try:rc=self.p.wait(timeout=2)
        except BaseException as q:err('cleanup_wait',exc_record(q,'cleanup'));rc=self.p.poll()
        if rc!=0:err('nonzero_exit',status_tuple(rc))
        if self.out:err('unexpected_stdout_cleanup',{'bytes':len(self.out),'sha256':sha(bytes(self.out))})
        if self.err_count>self.stderr_cap:err('stderr_cap',{'bytes':self.err_count,'limit':self.stderr_cap})
        self.sample(force=True)
        for f in(self.p.stdout,self.p.stderr):
            self.unreg(f)
            try:f.close()
            except BaseException as q:err('pipe_close',exc_record(q,'cleanup'))
        self.sel.close();self.closed=self.p.poll()is not None
        self.close_evidence={'phase':list(self.phase),'pid':self.p.pid,'calls':self.calls,'preclose':status_tuple(pre),'exit':status_tuple(rc),'deliberate_kill':kill_sent,'timed_out':timed_out,'closed':self.closed,'elapsed_seconds':time.monotonic()-begin,'lifetime_seconds':time.monotonic()-self.start,'stderr_bytes':self.err_count,'stderr_sha256':self.err_hash.hexdigest(),'stderr_prefix_hex':bytes(self.err_prefix).hex(),'stderr_capture_bytes':len(self.err_prefix),'stderr_truncated':self.err_count>len(self.err_prefix),'host_min_available_kib':self.host_min,'sampled_child_peak_rss_kib':self.child_peak,'errors':errors,'events':self.events}
        return self.close_evidence

class Proxy:
    def __init__(self,manager,arm):self.manager=manager;self.arm=arm
    def call(self,op,**kwargs):return self.manager.call(self.arm,op,kwargs)

class SerialManager:
    """One active child. phase = arm+operation, or one child per request.
    Failure/cleanup retained as separate structured fields by authored driver.
    """
    def __init__(self,commands,mode='phase-serial',timeout=120,close_timeout=10,min_available_kib=MIN_AVAILABLE_KIB,stderr_cap=STDERR_CAP):
        if mode not in ('phase-serial','fresh-per-rpc'):raise ValueError('unknown transport mode')
        self.commands=commands;self.mode=mode;self.timeout=timeout;self.close_timeout=close_timeout;self.min_available_kib=min_available_kib;self.stderr_cap=stderr_cap;self.active=None;self.children=[];self.cleanup_errors=[];self.calls=[];self.max_live=0;self.launches=0;self.start=time.monotonic();self.resources_before=os_resource_snapshot()
    def proxies(self):return {a:Proxy(self,a)for a in self.commands}
    def _close_active(self):
        if self.active is None:return []
        child=self.active;rec=child.close();self.children.append(rec)
        if rec['closed']:self.active=None
        else:raise TransportFault('live_child_after_close','cleanup',rec['exit'])
        errors=[{'phase':rec['phase'],'pid':rec['pid'],**x}for x in rec['errors']];self.cleanup_errors.extend(errors);return errors
    def call(self,arm,op,kwargs):
        phase=(arm,op);start=time.monotonic()
        if self.active is not None and (self.active.phase!=phase or self.mode=='fresh-per-rpc'):
            errs=self._close_active()
            if errs:raise TransportFault('prior_child_close_failure','cleanup',errs)
        if self.active is None:
            avail=mem_available()
            if avail is not None and avail<self.min_available_kib:raise TransportFault('host_headroom','resource_guard',{'available_kib':avail,'required_kib':self.min_available_kib})
            self.active=Child(self.commands[arm],phase,self.timeout,self.close_timeout,self.stderr_cap);self.launches+=1;self.max_live=max(self.max_live,1)
        if self.active.phase!=phase:raise TransportFault('phase_overlap','invariant')
        out,elapsed,size=self.active.call(op,kwargs);e=self.active.events[-1]
        if self.mode=='fresh-per-rpc':
            errs=self._close_active()
            if errs:raise TransportFault('request_child_close_failure','cleanup',errs)
        full=time.monotonic()-start
        self.calls.append({'arm':arm,'op':op,'request_sha256':e['request_sha256'],'semantic_sha256':e['semantic_sha256'],'response_sha256':e['response_sha256'],'request_bytes':e['request_bytes'],'response_bytes':size,'reply_seconds':elapsed,'transport_seconds':full})
        return out,full,size
    def finish(self,primary=None):
        """Never masks primary; cleanup record separately and no live child.
        Returns diagnostic envelope; caller treats any failure as terminal.
        """
        try:self._close_active()
        except BaseException as q:self.cleanup_errors.append(exc_record(q,'cleanup'))
        active=None if self.active is None else status_tuple(self.active.p.poll())
        return {'mode':self.mode,'primary':primary,'cleanup_errors':self.cleanup_errors,'children':self.children,'calls':self.calls,'max_simultaneous_live_children':self.max_live,'launches':self.launches,'elapsed_seconds':time.monotonic()-self.start,'active_after_finish':active,'resources_before':self.resources_before,'resources_after':os_resource_snapshot(),'max_child_rss_kib_cumulative':resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,'status':'pass' if primary is None and not self.cleanup_errors and self.active is None else 'terminal_failure'}
