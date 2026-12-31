'use strict';
const $=i=>document.getElementById(i),el=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;return e};
const tr=(en,pt)=>document.documentElement.lang==='en'?en:pt;
let before=null;
// Same idea as the app: with an error, the list stays on the last good version.
function show(){
  const fail=t=>{$('error').textContent=t;$('error').hidden=false};let v;
  try{v=JSON.parse($('json').value)}catch(e){const s=$('json').value,m=/position (\d+)/.exec(e.message),l=/line (\d+)/.exec(e.message),n=l?l[1]:m?s.slice(0,+m[1]).split('\n').length:null;
    return fail((n?tr('Error on line ','Erro na linha ')+n:tr('Error in the file','Erro no arquivo'))+tr('. The list shows the last good version.','. A lista mostra a última versão boa.'))}
  const ps=v&&v.projects;if(!ps||typeof ps!=='object'||Array.isArray(ps))return fail(tr('The file needs a “projects” field with the list.','O arquivo precisa ter um campo “projects” com a lista.'));
  const good=[],bad=[];for(const[k,p]of Object.entries(ps))(p&&typeof p.name==='string'&&p.name.trim()&&typeof p.category==='string'&&p.category.trim()?good:bad).push([k,p]);
  $('error').hidden=!bad.length;if(bad.length)$('error').textContent=bad[0][0]+tr(': the field “name” or “category” is missing.',': falta o campo “name” ou “category”.');
  const cats=new Map();for(const x of good){const c=x[1].category;if(!cats.has(c))cats.set(c,[]);cats.get(c).push(x)}
  const now=new Map(good.map(([k,p])=>[k,JSON.stringify(p)]));
  $('result').replaceChildren(...[...cats].flatMap(([c,xs])=>{const g=el('div','gr',c);g.append(el('span','',xs.length));return[g,...xs.map(([k,p])=>{
    const li=el('div','li'+(before&&before.get(k)!==now.get(k)?' new':'')),i=el('i','',[...p.name.trim()][0].toUpperCase());let h=0;for(const x of k)h=(h*31+x.charCodeAt(0))%360;
    i.style.background=`oklch(.62 .09 ${h} / .25)`;i.style.color=`oklch(.84 .08 ${h})`;li.append(i,el('b','',p.name),el('small','',typeof p.type==='string'?p.type:''));return li})]}));
  before=now}
$('json').addEventListener('input',show);show();
fetch('https://api.github.com/repos/fernandobelotto/omnia/releases/latest').then(r=>r.ok?r.json():null).then(r=>{if(r&&/^v\d+\.\d+\.\d+$/.test(r.tag_name))$('version').textContent=tr('Version ','Versão ')+r.tag_name.slice(1)}).catch(()=>{});
