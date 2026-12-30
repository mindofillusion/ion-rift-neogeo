"""Les copies de registre de LLVM 19 détruisent le CCR du M68000.
Décider la branche immédiatement, puis exécuter les copies sur chaque chemin.
Réservé aux séquences du backend Rust, sans étiquette entre test et branche.
"""
from pathlib import Path
import re,subprocess,os,tempfile
from object51 import Object
from verify68 import require
from batch114t import PRE,END

def spills(text):
    """Séparer les sauvegardes MOVEM.L que LLVM place à deux octets d'écart."""
    changes=[]
    def rewrite(m):
        code=m[0]
        if 'movem.l' not in code:return code
        slot=re.compile(r'\((\d+),%sp\)')
        sizes={}
        others=set()
        for line in code.splitlines():
            pos=slot.search(line)
            if not pos:continue
            n=int(pos[1])
            if re.match(r'^\s*movem\.l\s+',line) and '/' not in line and '-' not in line:
                sizes.setdefault(n,set()).add('save' if line.rstrip().endswith('%sp)') else 'load')
            else:others.add(n)
        conflicts=[n for n in sizes if n+2 in sizes and n not in others and len(sizes[n])==2]
        if not conflicts:return code
        n=int(m[1])
        require(not re.search(r'-\(%sp\)|\(%sp\)\+|^\s*(?:add|sub)a?\.[wl]\s+[^#].*,\s*%sp\s*$',code,re.M),"Pile dynamique non gérée")
        require(all(0<=k<n-2 for k in conflicts),"Emplacement de pile incompatible")
        slots={k:n+4*i for i,k in enumerate(sorted(conflicts))}
        delta=len(slots)*4
        require(n+delta<32760,"Pile hors plage")
        changes.extend(conflicts)
        def fix(p):
            k=int(p[1])
            return f"({slots.get(k,k+delta if k>=n else k)},%sp)"
        code=slot.sub(fix,code)
        code,times=re.subn(r'((?:add|sub)a\.l\s+#)'+str(n)+r'(,\s*%sp)',lambda p:p[1]+str(n+delta)+p[2],code)
        require(times>=2,"Épilogue de pile absent")
        return code
    updated=re.sub(r'^\s*suba\.l\s+#(\d+),\s*%sp\s*\n.*?(?=^\.Lfunc_end\d+:)',rewrite,text,flags=re.S|re.M)
    return updated,changes

def protect(text):
    result=[]
    branches=[]
    # Si un second Bcc réutilise la même condition au point de jonction,
    # la branche non prise doit rester non prise malgré les MOVE de copie.
    chain=re.compile(r'^(?P<first>[ \t]+(?P<cc>b(?:eq|ne|lt|ge|le|gt|cs|cc|hi|ls))[ \t]+(?P<label>\.LBB\w+)\n)(?P<copies>(?:[ \t]+move(?:\.[bwl]|q)[ \t]+[^\n]+\n)+)(?P<tail>(?P=label):\n[ \t]+(?P=cc)[ \t]+\.LBB\w+\n)',re.M)
    def keep_condition(m):
        end=m['label']+'_unchanged'
        branches.append(text.count("\n",0,m.start())+1)
        return m['first']+m['copies']+'    bra '+end+'\n'+m['tail']+end+':\n'
    text=chain.sub(keep_condition,text)
    lines=text.splitlines()

    for i,line in enumerate(lines):
        match=re.fullmatch(r'\s*(b(?:cs|cc|lt|ge|le|gt|lo|hi|ls|eq|ne|mi|pl))\s+(\.LBB\w+)\s*',line)
        if match:
            start=i
            while start and re.match(r'^\s*move(?:\.[bwl]|q)\s+',lines[start-1]):
                start-=1
            if (start<i and start and any(not re.search(r',\s*%a\d\s*$',v) for v in lines[start:i])
                and re.match(r'^\s*(?:sub\.[bwl]|cmpi?\.[bwl]|btst)\s+',lines[start-1])):
                branches.append(i+1)
                label=".Lir68_ccr_"+str(i)
                del result[-(i-start):]
                result += ["    "+match[1]+" "+label]+lines[start:i]+["    bra "+label+"_end",label+":"]
                result += lines[start:i]+["    bra "+match[2],label+"_end:"]
                continue
        result.append(line)
    return "\n".join(result)+"\n",branches

def assemble_3d(text,original,folder):
    clean,changes=spills(text)
    asm,branches=protect(clean)
    if not branches and not changes:return None,[]
    obj=Object(original)
    # Conserver les octets et les trois références du noyau à vérifier.
    for i,n in enumerate(obj.names):
        if not n.startswith(".text."):continue
        code=bytes(obj.contents(i))
        if not(code.startswith(PRE) and code.endswith(END) and len(code)==230):continue
        rel=[j for j,s in enumerate(obj.sh) if s[1]==4 and s[7]==i]
        require(len(rel)==1,"Références de lot")
        import struct
        entries=list(struct.iter_unpack(">IIi",obj.contents(rel[0])))
        table=obj.syms[obj.sh[rel[0]][6]]
        require([(a,b&255,c) for a,b,c in entries]==[(60,1,0),(122,1,0),(142,1,0)] and
                [table[t>>8][0] for _,t,_ in entries[1:]]==["ir68_mul16"]*2,"Relocations du lot")
        a=asm.index("\n"+n[6:]+":\n")+len(n[6:])+3
        b=asm.index(".Lfunc_end",a)
        target=re.search(r"move.l\s+#([.\w]+),\s*%a2",asm[a:b])[1]
        def blob(raw):return ".byte "+",".join(map(str,raw))+"\n"
        asm=asm[:a]+blob(code[:60])+".long "+target+"\n"+blob(code[64:122])+".long ir68_mul16\n"+blob(code[126:142])+".long ir68_mul16\n"+blob(code[146:])+asm[b:]
    asm="".join(re.sub(r'(?<=[\s,#])\$([a-fA-F0-9]+)\b',r'0x\1',line) if not line.lstrip().startswith(".") else line for line in asm.splitlines(True))
    # MOVEA.W étend le signe vers 32 bits. EXT n’accepte que Dn.
    asm=re.sub(r'ext\.l\s+(%a[0-6])(?=\s+move\.[bwl])',r'movea.w \1,\1',asm)
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        a=Path(temp)/"guard.s"
        a.write_text(asm)
        local=Path(__file__).resolve().parents[2]/"tmp/ir68-as/usr"
        binary=local/"bin/m68k-linux-gnu-as"
        env=os.environ.copy()
        env["LD_LIBRARY_PATH"]=str(local/"lib/x86_64-linux-gnu")+":"+env.get("LD_LIBRARY_PATH","")
        subprocess.run([os.environ.get("IR68_AS",str(binary) if binary.exists() else "m68k-linux-gnu-as"),"-m68000","-o",a.with_suffix(".o"),a],check=True,env=env)
        return a.with_suffix(".o").read_bytes(),branches
