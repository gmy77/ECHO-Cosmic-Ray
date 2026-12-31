export const REF = { OULU:114.07, ROME:129.16 };
export const EVENTS = {
 gle74:{name:'GLE 74 · maggio 2024',file:'event_may2024.bin',kind:'GLE',onset:'2024-05-11T01:50:00Z'},
 fd2024:{name:'Forbush · maggio 2024',file:'event_may2024.bin',kind:'FD'},
 gle66:{name:'GLE 66 · ottobre 2003',file:'event_gle66.bin',kind:'GLE',onset:'2003-10-29T21:30:00Z'},
 gle69:{name:'GLE 69 · gennaio 2005',file:'event_gle69.bin',kind:'GLE',onset:'2005-01-20T06:51:00Z'},
 gle71:{name:'GLE 71 · maggio 2012',file:'event_gle71.bin',kind:'GLE',onset:'2012-05-17T01:43:00Z'},
 fd1991:{name:'Forbush · giugno 1991',file:'event_fd1991.bin',kind:'FD'},
 fd2003:{name:'Forbush · novembre 2003',file:'event_fd2003.bin',kind:'FD'},
 fd2015:{name:'Forbush · giugno 2015',file:'event_fd2015.bin',kind:'FD'},
 fd2023:{name:'Forbush · aprile 2023',file:'event_fd2023.bin',kind:'FD'}
};
export function utc(s) { if(typeof s !== 'string') return NaN; let t=s.trim().replace(' ','T'); if(!/(?:Z|[+-]\d\d:\d\d)$/i.test(t)) t+='Z'; return Date.parse(t); }
export function numeric(x) { if(x===null||x===undefined||typeof x==='boolean'||String(x).trim()==='') return NaN; return Number(String(x).trim().replace(',','.')); }
export function sortedUnique(points) { return [...new Map(points.filter(p=>Number.isFinite(p[0])&&Number.isFinite(p[1])).map(p=>[p[0],p[1]])).entries()].sort((a,b)=>a[0]-b[0]); }
export function parseNmdb(text) {
 const lines=text.split(/\r?\n/); let columns=[];
 for(const line of lines){ const s=line.trim(); if(/^[A-Z0-9]{4}(\s+[A-Z0-9]{4})+$/.test(s)) columns=s.split(/\s+/); }
 if(!columns.includes('OULU')||!columns.includes('ROME')) throw Error('Intestazione stazioni NMDB non riconosciuta');
 const result={OULU:[],ROME:[]};
 for(const line of lines){const parts=line.trim().split(';'); if(!/^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}$/.test(parts[0])||parts.length<columns.length+1)continue;const t=utc(parts[0]);for(const code of Object.keys(result)){const v=numeric(parts[1+columns.indexOf(code)]);if(Number.isFinite(t)&&v>1)result[code].push([t,v]);}}
 for(const code of Object.keys(result)) result[code]=sortedUnique(result[code]); return result;
}
export function bins(points, interval=300000, minCount=3) { const groups=new Map();for(const [t,v] of points){if(!Number.isFinite(v))continue;const key=Math.floor(t/interval)*interval;const a=groups.get(key)||[];a.push(v);groups.set(key,a);}return [...groups].filter(([,v])=>v.length>=minCount).map(([t,v])=>[t,v.reduce((a,b)=>a+b,0)/v.length]).sort((a,b)=>a[0]-b[0]); }
export function readNoaa(rows,key,filter=()=>true) { if(!Array.isArray(rows))throw Error('Formato NOAA non riconosciuto');return sortedUnique(rows.filter(filter).map(r=>[utc(r.time_tag),numeric(r[key])])); }
export function median(list){if(!list.length)return NaN;const a=[...list].sort((a,b)=>a-b);return a[Math.floor(a.length/2)];}
export function decodeGrid(buffer) { const d=new DataView(buffer); if(d.byteLength<28||String.fromCharCode(...new Uint8Array(buffer,0,4))!=='NMDA'||d.getUint16(4,true)!==1)throw Error('Asset NMDA non valido');const n=d.getUint16(6,true),k=d.getUint32(8,true),t0=Number(d.getBigInt64(12,true))*1000,step=d.getUint32(20,true)*1000,offset=28+n*4;if(!n||!k||!step||offset+n*k*4>d.byteLength)throw Error('Asset NMDA incompleto');const codes=Array.from({length:n},(_,i)=>String.fromCharCode(...new Uint8Array(buffer,28+i*4,4)).trim());const value=(j,i)=>d.getFloat32(offset+(j*n+i)*4,true);const base=codes.map((_,i)=>median(Array.from({length:Math.min(k,Math.floor(21600000/step))},(_,j)=>value(j,i)).filter(Number.isFinite)));const active=new Set();const points=[];for(let j=0;j<k;j++){const row=[];for(let i=0;i<n;i++){const v=value(j,i);if(Number.isFinite(v)&&base[i]>0){row.push(Math.fround((Math.fround(v/base[i])-1)*100));active.add(codes[i]);}}const m=median(row);if(Number.isFinite(m))points.push([t0+j*step,m]);}return{points,step,t0,end:t0+(k-1)*step,active:active.size}; }
export function eventSummary(grid,event){const min=grid.points.reduce((a,b)=>b[1]<a[1]?b:a,[NaN,Infinity]);const anchor=event.onset?utc(event.onset):(min[1]<0?min[0]:NaN);if(!Number.isFinite(anchor)||anchor<grid.t0||anchor>grid.end)throw Error('Riferimento evento non disponibile');return{...grid,min,anchor,points:grid.points.filter(([t])=>Math.abs(t-anchor)<=86400000).map(([t,v])=>[(t-anchor)/3600000,v])};}
