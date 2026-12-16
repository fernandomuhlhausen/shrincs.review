// Random patterns and texts for js::regex. usage: bun rules-regex.ts re.json <seed>
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
import {source} from "./random.ts"; const {pick,chance,int}=source(Number(process.argv[3] ?? 9));
const A=["a","blocked","o[1-9]","\\b","\\B","^","$",".","\\d","\\w","\\W","\\s","\\S","[^a-z0-9]","[\\w.-]","[^\\s]","\\-","\\/","\\_","]","}","{","a{,3}","a{2}","a{1,}","é","ſ","K","\\u017f","\\x41","\\.","\\\\","(?i)","[\\b]","\\0","\\cA","\\p{L}","😀","[😀]","\\u{61}","-","gpt","İ","ß","[A-z]","[_-a]","[a-","(","\\1","\\k<n>","σ"];
const Q=["","","","","*","+","?","*?","{2,3}","{1}"]; const G=["(","(?:","(?=","(?!","(?<=","(?<!","(?<n>"];
const rec=(d:number):string=>{let o="";for(let i=0;i<1+int(3);i++){ if(d&&chance(.3)) o+=pick(G)+rec(d-1)+(chance(.3)?"|"+rec(d-1):"")+")"+pick(Q); else o+=pick(A)+pick(Q);} return o;};
const T=["a","A","aa","blocked","BLOCKED"," ","o3","O1","gpt","_","-","/","é","É","ſ","s","S","K","k","İ","i","ı","ß","ẞ","😀","\n","\t","\u0085","\ufeff","]","{","}","a{,3}","\\",".","1","\u0001","\b","p{L}","u{61}","Σ","ς","x41","aaaaa","z","\0"];
const o:any[]=[];for(let i=0;i<60000;i++){const p=rec(2);const t=Array.from({length:int(5)},()=>pick(T)).join(""); let r:any; try{const m=new RegExp(p,"i").exec(t); if(m&&(!(m[0] as any).isWellFormed()||!(t.slice(0,m.index) as any).isWellFormed())) continue; r=m?[Buffer.byteLength(t.slice(0,m.index)),m[0]]:0;}catch{r=null} o.push([p,t,r]);}
await Bun.write(process.argv[2]!,JSON.stringify(o));
