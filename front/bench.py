"""bench.py ROUNDS SECONDS NAME=PROGRAM... : each kind of item and count; medians of wall and processor, the most memory, over the first."""
import os,random,statistics as st,subprocess,sys,time
rounds,secs=int(sys.argv[1]),float(sys.argv[2]); progs=dict(a.split("=",1) for a in sys.argv[3:]); base=list(progs)[0]
def run(p,op,n,times):
    t=time.perf_counter(); q=subprocess.Popen([p,op,str(n),str(times)],stdout=subprocess.PIPE); out=q.stdout.read(); _,s,u=os.wait4(q.pid,0); q.returncode=s
    if s: sys.exit(f"{p} {op} {n}: {s}")
    return time.perf_counter()-t,u.ru_utime+u.ru_stime,u.ru_maxrss,out
for op in os.environ.get("OPS","int double pair16 place32 wide136 set map").split():
    for n in map(int,os.environ.get("COUNTS","1 10 1000 100000").split()):
        times=1
        while (took:=run(progs[base],op,n,times)[0])<secs and times<10**9: times=max(times*2,int(times*min(100,secs/took)*1.1))
        got={k:[] for k in progs}; said=set()
        for _ in range(rounds):
            for k in random.sample(list(progs),len(progs)): r=run(progs[k],op,n,times); got[k].append(r[:3]); said.add(r[3])
        if len(said)>1: sys.exit(f"WRONG {op} {n}")
        m={k:[st.median(x) for x in zip(*v)] for k,v in got.items()}; b=m[base]
        print(f"ROW {op:9} {n:8} {b[0]/times*1e9:12.1f} ns ",*(f"{k} {v[0]/b[0]:.2f} cpu {v[1]/b[1]:.2f} mem {v[2]/b[2]:.2f} |" for k,v in m.items() if k!=base),flush=True)
