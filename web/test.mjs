import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {parseNmdb,bins,readNoaa,decodeGrid,eventSummary,EVENTS,utc} from './data.mjs';
const text='# STATION: ROME, OULU\n           ROME     OULU\n2024-05-11 00:01:00;120;100\n2024-05-11 00:02:00;121;null\n2024-05-11 00:03:00;122;101\n';
const p=parseNmdb(text);assert.equal(p.ROME.length,3); assert.equal(p.OULU.length,2); assert.equal(p.OULU[0][1],100); assert.equal(bins(p.ROME)[0][1],121);assert.equal(bins(p.OULU).length,0);
assert.equal(readNoaa([{time_tag:'2024-05-11T00:01:00',flux:null},{time_tag:'2024-05-11T00:02:00',flux:0.5}],'flux').length,1);assert.equal(utc('2024-05-11 00:00:00'),Date.parse('2024-05-11T00:00:00Z'));
for(const [key,e] of Object.entries(EVENTS)){const b=readFileSync(new URL('../assets/atlas/events/'+e.file,import.meta.url));const g=decodeGrid(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));const v=eventSummary(g,e);assert.ok(v.points.length>100,key);assert.ok(v.active>=7,key);if(e.kind==='FD') assert.ok(v.points.some(([h,y])=>h===0&&y<0),key);if(key==='gle74')assert.equal(v.anchor,Date.parse('2024-05-11T01:50:00Z'));if(key==='fd2024'){assert.equal(v.anchor,Date.parse('2024-05-11T00:00:00Z'));assert.ok(Math.abs(v.min[1]+11.21)<.01);}}
console.log('OK: NMDB, GOES, intervalli mancanti, UTC, nove eventi e riferimenti maggio 2024');
