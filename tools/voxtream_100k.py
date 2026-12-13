import collections, csv, hashlib, importlib.util, json, os, random, re, subprocess, sys, types, unicodedata
from pathlib import Path
V=Path("voxtream-src").resolve()
sys.path.insert(0,str(V))
# Bypass unrelated package initializer (English G2P); use original BE G2P and vocabulary.
p=types.ModuleType("voxtream.utils.text");p.__path__=[str(V/"voxtream/utils/text")];sys.modules[p.__name__]=p
from voxtream.utils.dataset.phoneme_vocab import PhonemeVocab, split, ROOT_UNK
from voxtream.utils.text.g2p import build_g2p
v=PhonemeVocab.load(Path("phoneme_vocab.json"))
g=build_g2p("be")
assert g.lib.version.startswith("1.52"),g.lib.version
inv=[re.sub(r"\\u([0-9A-Fa-f]{4})",lambda m:chr(int(m[1],16)),s.split("=",1)[1]) for s in Path("resources/str/out_ipa.txt").read_text().splitlines() if "=" in s]
inv=sorted(set(inv),key=lambda x:(-len(x),x))
def native_phones(s):
    out=[]; pos=0; prefix=""
    while pos<len(s):
        if s[pos] in "ˈˌ": prefix+=s[pos];pos+=1;continue
        if s[pos].isspace():pos+=1;continue
        ph=next((x for x in inv if s.startswith(x,pos)),None)
        if ph is None: raise ValueError(f"unparsed {s[pos:]} in {s}")
        pos+=len(ph)
        while pos<len(s) and s[pos]=="ː":ph+="ː";pos+=1
        out.append(prefix+ph);prefix=""
    if prefix:raise ValueError(s)
    return out
def move_stress(phones):
    out=[];pending=""
    for ph in phones:
        if ph[:1] in ("ˈ","ˌ"):pending=ph[0];ph=ph[1:]
        if pending and ph[0] in "aeiouɑɐɒæəɚɛɜɝɞɨɪɔøœɶʉʊʌɯɤʏ":ph=pending+ph;pending=""
        out.append(ph)
    return out
def edit(a,b):
    if a==b:return 0
    prev=list(range(len(b)+1))
    for i,x in enumerate(a,1):
        curr=[i]
        for j,y in enumerate(b,1):curr.append(min(curr[-1]+1,prev[j]+1,prev[j-1]+(x!=y)))
        prev=curr
    return prev[-1]
# Distinct stressed dictionary word forms, deterministic uniform type sample, not frequency-weighted.
keys=set()
for line in Path("reference/dictionary.tsv").open():
    kind,key,*_=line.rstrip("\n").split("\t")
    key=unicodedata.normalize("NFC",key).replace("'","ʼ")
    if kind=="prefix" and re.fullmatch("[абвгґдеёжзійклмнопрстуўфхцчшыьэюяʼ\u0301]+",key) and len(key.replace("\u0301",""))>=2 and key.count("\u0301")==1:
        keys.add(key)
assert len(keys)>=100000,len(keys)
words=random.Random(42).sample(sorted(keys),100000)
Path("words.txt").write_text("\n".join(words)+"\n")
bin=Path("reference/belg2p-rs-linux-x64");bin.chmod(0o755)
res=subprocess.run([str(bin.resolve()),"reference/dictionary.fst"],input=Path("words.txt").read_text(),text=True,capture_output=True,check=True)
native=res.stdout.splitlines();assert len(native)==len(words),(len(native),len(words))
counts=collections.Counter(); unknown=collections.Counter(); inv_counts=collections.Counter(); attr_loss=collections.Counter(); examples=[]
with open("comparison.tsv","w") as f:
    w=csv.writer(f,delimiter="\t");w.writerow(["stressed_word","espeak_phones","belg2p_ipa","belg2p_phones","espeak_rows","belg2p_rows","root_edits","all_stream_edits","stress_normalized_edits"])
    for word,ipa in zip(words,native):
        plain=word.replace("\u0301","")
        a=g(plain)
        ap=[x for grp in a.phones for x in grp]
        bp=native_phones(ipa)
        if not ap or not bp:raise ValueError((word,ap,bp))
        ar=[tuple(v.row(x)) for x in ap];br=[tuple(v.row(x)) for x in bp]
        for name,phones,rows in [("espeak",ap,ar),("belg2p",bp,br)]:
            counts[name+"_phones"]+=len(rows)
            counts[name+"_unk"]+=sum(x[0]==ROOT_UNK for x in rows)
            counts[name+"_unk_words"]+=any(x[0]==ROOT_UNK for x in rows)
            for ph,row in zip(phones,rows):
                inv_counts[(name,ph)]+=1
                if row[0]==ROOT_UNK:unknown[(name,ph)]+=1
                parts=split(ph)
                if parts.marks and parts.marks not in v.mark_to_id:attr_loss[(name,parts.marks)]+=1
        aroot=[x[0] for x in ar];broot=[x[0] for x in br]
        rd=edit(aroot,broot);fd=edit(ar,br)
        sn=edit([tuple(v.row(x)) for x in move_stress(ap)],[tuple(v.row(x)) for x in move_stress(bp)])
        counts.update({"words":1,"exact_root_words":aroot==broot,"exact_full_words":ar==br,"equal_length_words":len(ar)==len(br),"root_edits":rd,"full_edits":fd,"stress_normalized_edits":sn,"stress_only_words":aroot==broot and [x[:1]+x[2:] for x in ar]==[x[:1]+x[2:] for x in br] and ar!=br})
        w.writerow([word,"|".join(ap),ipa,"|".join(bp),json.dumps(ar),json.dumps(br),rd,fd,sn])
        if len(examples)<20:examples.append([word,ap,bp,rd,fd])
        if counts["words"]%20000==0:print("progress",counts["words"],flush=True)
out={"counts":dict(counts),"percent":{"root_edit_rate":100*counts["root_edits"]/counts["espeak_phones"],"all_stream_edit_rate":100*counts["full_edits"]/counts["espeak_phones"],"stress_normalized_edit_rate":100*counts["stress_normalized_edits"]/counts["espeak_phones"],"exact_root_words":100*counts["exact_root_words"]/100000,"exact_full_words":100*counts["exact_full_words"]/100000,"belg2p_unk_rate":100*counts["belg2p_unk"]/counts["belg2p_phones"]},"unknown":[[a,b,n] for (a,b),n in unknown.most_common()],"attribute_loss":[[a,b,n] for (a,b),n in attr_loss.most_common()],"examples":examples,"inventory_counts":[[a,b,n] for (a,b),n in inv_counts.most_common()],"sample_population":len(keys),"sample_sha256":hashlib.sha256(Path("words.txt").read_bytes()).hexdigest(),"espeak_version":g.lib.version,"voxtream_commit":subprocess.check_output(["git","-C",str(V),"rev-parse","HEAD"],text=True).strip()}
Path("report.json").write_text(json.dumps(out,ensure_ascii=False,indent=2))
print("RESULT",json.dumps({k:v for k,v in out.items() if k!="inventory_counts"},ensure_ascii=False),flush=True)
