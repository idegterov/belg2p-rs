"""Paired audit against the exact saved 100k baseline, using the official v3 tokenizer."""
import collections, csv, hashlib, importlib.util, json, subprocess, sys
from pathlib import Path
src=Path("voxtream-src/voxtream/utils/dataset/phoneme_vocab.py")
spec=importlib.util.spec_from_file_location("official_vocab",src)
pv=importlib.util.module_from_spec(spec);sys.modules[spec.name]=pv;spec.loader.exec_module(pv)
v=pv.PhonemeVocab.load(Path("baseline/phoneme_vocab.json"))
words=Path("baseline/words.txt").read_bytes()
assert hashlib.sha256(words).hexdigest()=="33d675ed545c40c4c27dcc263d3ead7eed300e213e82eb90fb3696ef9829e839"
lines=words.decode().splitlines();assert len(lines)==100000
def run(mode):
    cmd=["target/release/belg2p-rs"]+mode+["reference/dictionary.fst"]
    return subprocess.run(cmd,input=words,capture_output=True,check=True).stdout.decode().splitlines()
native=run([]);adapted=run(["--voxtream3"])
assert len(native)==len(adapted)==len(lines)
def edit(a,b):
    if a==b:return 0
    prev=list(range(len(b)+1))
    for i,x in enumerate(a,1):
        curr=[i]
        for j,y in enumerate(b,1):curr.append(min(curr[-1]+1,prev[j]+1,prev[j-1]+(x!=y)))
        prev=curr
    return prev[-1]
def move_stress(phones):
    out=[];pending=""
    for ph in phones:
        if ph[:1] in ("ˈ","ˌ"):pending=ph[0];ph=ph[1:]
        if pending and ph[0] in "aeiouɑɐɒæəɚɛɜɝɞɨɪɔøœʉʊʌɯɤʏ":ph=pending+ph;pending=""
        out.append(ph)
    return out
def rows(phones):return [tuple(v.row(x)) for x in phones]
def roots(r):return [x[0] for x in r]
def without_stress(r):return [x[:1]+x[2:] for x in r]
def phones(s):return [p for word in s.split() for p in word.split("|")]
c=collections.Counter();unknown=collections.Counter();attrs=collections.Counter();examples=[]
with open("baseline/comparison.tsv") as f,open("adapter_comparison.tsv","w") as out:
    reader=csv.DictReader(f,delimiter="\t")
    w=csv.writer(out,delimiter="\t");w.writerow(["word","espeak_phones","native_ipa","adapted_phones","adapted_rows","root_edits","all_stream_edits","stress_normalized_edits","no_stress_edits"])
    for i,(word,old,new,row) in enumerate(zip(lines,native,adapted,reader,strict=True)):
        assert row["stressed_word"]==word
        assert row["belg2p_ipa"]==old,(word,row["belg2p_ipa"],old)
        ar=[tuple(x) for x in json.loads(row["espeak_rows"])]
        br=[tuple(x) for x in json.loads(row["belg2p_rows"])]
        ap=phones(row["espeak_phones"]);bp=phones(row["belg2p_phones"]);cp=phones(new);cr=rows(cp)
        assert cp and all(cp)
        c.update({"words":1,"espeak_phones":len(ar),"native_phones":len(br),"adapted_phones":len(cr),"native_unchanged":1,
          "native_unk":sum(x[0]==pv.ROOT_UNK for x in br),"native_unk_words":any(x[0]==pv.ROOT_UNK for x in br),
          "adapted_unk":sum(x[0]==pv.ROOT_UNK for x in cr),"adapted_unk_words":any(x[0]==pv.ROOT_UNK for x in cr),
          "native_root_edits":int(row["root_edits"]),"native_full_edits":int(row["all_stream_edits"]),
          "native_stress_normalized_edits":int(row["stress_normalized_edits"]),
          "native_no_stress_edits":edit(without_stress(ar),without_stress(br)),
          "native_exact_root_words":roots(ar)==roots(br),"native_exact_full_words":ar==br,
          "adapted_exact_root_words":roots(ar)==roots(cr),"adapted_exact_full_words":ar==cr,
          "adapted_equal_length_words":len(ar)==len(cr),
          "adapted_single_primary_stress_words":sum(x[1]==1 for x in cr)==1})
        for ph,r in zip(cp,cr):
            if r[0]==pv.ROOT_UNK:unknown[ph]+=1
            parts=pv.split(ph)
            if parts.marks and parts.marks not in v.mark_to_id:attrs[parts.marks]+=1
        rd=edit(roots(ar),roots(cr));fd=edit(ar,cr)
        sn=edit(rows(move_stress(ap)),cr);ns=edit(without_stress(ar),without_stress(cr))
        c.update({"adapted_root_edits":rd,"adapted_full_edits":fd,"adapted_stress_normalized_edits":sn,"adapted_no_stress_edits":ns})
        w.writerow([word,row["espeak_phones"],old,new,json.dumps(cr),rd,fd,sn,ns])
        if i<12:examples.append([word,row["espeak_phones"],old,new])
        if (i+1)%20000==0:print("progress",i+1,flush=True)
assert c["words"]==100000
percent={}
for mode in ("native","adapted"):
    for field in ("root_edits","full_edits","stress_normalized_edits","no_stress_edits"):
        percent[mode+"_"+field]=100*c[mode+"_"+field]/c["espeak_phones"]
    for field in ("unk_words","exact_root_words","exact_full_words"):
        percent[mode+"_"+field]=100*c[mode+"_"+field]/c["words"]
    percent[mode+"_unk_rate"]=100*c[mode+"_unk"]/c[mode+"_phones"]
result={"counts":dict(c),"percent":percent,"unknown":dict(unknown),"unrepresented_mark_combinations":dict(attrs),"examples":examples,"sample_sha256":hashlib.sha256(words).hexdigest(),"voxtream_commit":subprocess.check_output(["git","-C","voxtream-src","rev-parse","HEAD"],text=True).strip()}
Path("adapter_report.json").write_text(json.dumps(result,ensure_ascii=False,indent=2))
print("RESULT",json.dumps(result,ensure_ascii=False),flush=True)
assert c["adapted_unk"]==0 and not attrs
assert c["adapted_root_edits"]<c["native_root_edits"] and c["adapted_full_edits"]<c["native_full_edits"]
