'use strict';
const $=i=>document.getElementById(i),el=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;return e};
let antes=null;
// A mesma ideia do app: com erro, a lista continua na última versão boa.
function mostra(){
  const erro=t=>{$('erro').textContent=t;$('erro').hidden=false};let v;
  try{v=JSON.parse($('json').value)}catch(e){const s=$('json').value,m=/position (\d+)/.exec(e.message),l=/line (\d+)/.exec(e.message),n=l?l[1]:m?s.slice(0,+m[1]).split('\n').length:null;return erro(`Erro${n?' na linha '+n:' no arquivo'}. A lista mostra a última versão boa.`)}
  const ps=v&&v.projetos;if(!ps||typeof ps!=='object'||Array.isArray(ps))return erro('O arquivo precisa ter um campo “projetos” com a lista.');
  const bons=[],ruins=[];for(const[k,p]of Object.entries(ps))(p&&typeof p.nome==='string'&&p.nome.trim()&&typeof p.categoria==='string'&&p.categoria.trim()?bons:ruins).push([k,p]);
  $('erro').hidden=!ruins.length;if(ruins.length)$('erro').textContent=`${ruins[0][0]}: falta o campo “nome” ou “categoria”.`;
  const cats=new Map();for(const x of bons){const c=x[1].categoria;if(!cats.has(c))cats.set(c,[]);cats.get(c).push(x)}
  const agora=new Map(bons.map(([k,p])=>[k,JSON.stringify(p)]));
  $('saida').replaceChildren(...[...cats].flatMap(([c,xs])=>{const g=el('div','gr',c);g.append(el('span','',xs.length));return[g,...xs.map(([k,p])=>{
    const li=el('div','li'+(antes&&antes.get(k)!==agora.get(k)?' novo':'')),i=el('i','',[...p.nome.trim()][0].toUpperCase());let h=0;for(const x of k)h=(h*31+x.charCodeAt(0))%360;
    i.style.background=`oklch(.62 .09 ${h} / .25)`;i.style.color=`oklch(.84 .08 ${h})`;li.append(i,el('b','',p.nome),el('small','',typeof p.tipo==='string'?p.tipo:''));return li})]}));
  antes=agora}
$('json').addEventListener('input',mostra);mostra();
fetch('https://api.github.com/repos/fernandobelotto/omnia/releases/latest').then(r=>r.ok?r.json():null).then(r=>{if(r&&/^v\d+\.\d+\.\d+$/.test(r.tag_name))$('versao').textContent='Versão '+r.tag_name.slice(1)}).catch(()=>{});
