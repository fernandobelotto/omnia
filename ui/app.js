'use strict';
const T=window.__TAURI__,call=T.core.invoke,on=(e,f)=>T.event.listen(e,x=>f(x.payload)),win=T.window.getCurrentWindow();
const $=i=>document.getElementById(i),MID='http://media.localhost/';
/* Texts are written as tr('English','Português'), or as a pair where the language is only known later. */
let pt=false;const tr=(en,br)=>pt?br:en,say=x=>Array.isArray(x)?tr(...x):x,loc=()=>pt?'pt-BR':'en-US';
const el=(t,a={},...f)=>{const e=document.createElement(t);for(const[k,v]of Object.entries(a))if(v!=null&&v!==false){if(k.startsWith('on'))e[k]=v;else if(k==='class')e.className=v;else e.setAttribute(k,v===true?'':v)}e.append(...f.flat(9).filter(x=>x!=null&&x!==false&&x!==''));return e};
const svg=(d,vb=16,c='i')=>{const s=document.createElementNS('http://www.w3.org/2000/svg','svg');s.setAttribute('viewBox',`0 0 ${vb} ${vb}`);s.setAttribute('class',c);s.setAttribute('aria-hidden','true');s.innerHTML=d;return s};
const I={
 search:'<circle cx="7" cy="7" r="4.25"/><path d="M10.2 10.2 13.5 13.5"/>',all:'<path d="M2.5 4h11M2.5 8h11M2.5 12h7"/>',play:'<path d="M5 3.2 12.4 8 5 12.8z"/>',
 folder:'<path d="M2 4.5c0-.7.5-1.2 1.2-1.2h2.6l1.5 1.6h5.5c.7 0 1.2.5 1.2 1.2v5.4c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2z"/>',outside:'<path d="M6.5 3.5h-3v9h9v-3M9 3h4v4M13 3 7.5 8.5"/>',
 more:'<path d="M3.5 8h.01M8 8h.01M12.5 8h.01" stroke-width="2.2"/>',x:'<path d="m4 4 8 8M12 4l-8 8"/>',caret:'<path d="m4 6 4 4 4-4"/>',side:'<path d="m6 4 4 4-4 4"/>',file:'<path d="M4 2.5h5l3 3v8H4zM9 2.5v3h3"/>',
 down:'<path d="M8 3.5v9M4.5 9 8 12.5 11.5 9"/>',up:'<path d="M8 12.5v-9M4.5 7 8 3.5 11.5 7"/>',
 reload:'<path d="M13 8a5 5 0 1 1-1.5-3.6M13 2.5v2.7h-2.7"/>',cfg:'<path d="M2.5 5h6M12 5h1.5M2.5 11H4M7.5 11h6"/><circle cx="10.2" cy="5" r="1.6"/><circle cx="5.8" cy="11" r="1.6"/>',
 mini:'<path d="M4 8h8"/>',maxi:'<rect x="4" y="4" width="8" height="8" rx="1"/>',pencil:'<path d="M10.5 3 13 5.5 5.5 13H3v-2.5z"/>',trash:'<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.3 4.5l.6 8.5h6.2l.6-8.5"/>',copy:'<rect x="5.5" y="5.5" width="7.5" height="7.5" rx="1.2"/><path d="M3 10.5V4.2C3 3.5 3.5 3 4.2 3h6.3"/>',
 disk:'<path d="M8 2.5A5.5 5.5 0 1 0 13.5 8H8z"/><path d="M10.5 2.6a5.5 5.5 0 0 1 2.9 2.9h-2.9z"/>',
 star:'<path d="M8 2.2l1.75 3.6 3.95.55-2.87 2.76.7 3.93L8 11.15l-3.53 1.89.7-3.93L2.3 6.35l3.95-.55z"/>',
 sidebar:'<rect x="2.5" y="3" width="11" height="10" rx="1.8"/><path d="M9.5 3v10M5 6.5 6.5 8 5 9.5"/>'};
const ic=n=>svg(I[n]),PLAY='<path d="M2 1l9 5-9 5z"/>',STOP='<rect x="1.5" y="1.5" width="9" height="9" rx="1.5"/>';
/* Backup state: the shape changes along with the color. */
const ST={none:['var(--red)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="2.1 2.1"/>'],
 pending:['var(--amber)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M7 3.7a3.3 3.3 0 0 1 0 6.6z" fill="currentColor"/>'],
 ok:['var(--green)','<circle cx="7" cy="7" r="6.1" fill="currentColor"/><path d="m4.4 7.2 1.8 1.8 3.4-3.7" fill="none" stroke="var(--sheet)" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>'],
 github:['var(--faint)','<path d="M4 10.8a2.6 2.6 0 0 1-.2-5.2 3.4 3.4 0 0 1 6.5.7 2.3 2.3 0 0 1-.1 4.5z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>'],
 thirdparty:['var(--faint)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.4"/>'],
 missing:['var(--red)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M7 4.2v3.3M7 9.6h.01" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>'],
 reading:['var(--faint)','<path d="M3 7h.01M7 7h.01M11 7h.01" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>']};
const badge=(b,t)=>{const[c,d]=ST[b[0]]||ST.thirdparty,s=svg(d,14,'st');s.style.color=c;if(t){s.removeAttribute('aria-hidden');s.setAttribute('role','img');s.setAttribute('aria-label',b[1]);s.innerHTML=`<title>${b[1].replace(/[<&]/g,'')}</title>`+d}return s};
/* Same math as Explorer: 1 GB = 1024 MB. */
const size=b=>{if(b==null)return'';let i=0;b/=1024;while(b>=1000&&i<3){b/=1024;i++}return (b||i?Math.max(b,i?.1:1):0).toLocaleString(loc(),{maximumFractionDigits:i>1&&b<100?1:0})+' '+['KB','MB','GB','TB'][i]};
const longDate=m=>new Date(m).toLocaleDateString(loc(),{day:'numeric',month:'long',year:'numeric'});
const shortDate=m=>{if(!m)return'';const d=new Date(m);return d.toLocaleDateString(loc(),d.getFullYear()===new Date().getFullYear()?{day:'numeric',month:'short'}:{month:'short',year:'numeric'}).replace(/\.| de(?= )/g,'')};
const norm=s=>s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
const plural=(n,a,b)=>`${n.toLocaleString(loc())} ${n===1?a:b}`;

let PS=[],procs={},names={},marks=new Set(),stars=new Set(),sync={},current=null,detail=null,tab=null,requests=0,idx=new Map();
const pref=(k,v)=>{try{if(v===undefined)return localStorage.getItem(k);localStorage.setItem(k,v)}catch{return null}};
let view=pref('view')||'all',where=pref('where')||'all',order=pref('order')||'date',reverse=pref('reverse')==='1';
const folded=new Set();

const toast=t=>{const m=$('msg');m.textContent=t;m.hidden=false;clearTimeout(toast.t);toast.t=setTimeout(()=>m.hidden=true,4000)};
const run=async(c,a)=>{try{return await call(c,a)??true}catch(e){toast(String(e));return null}};
const copy=(t,ok)=>navigator.clipboard.writeText(t).then(()=>toast(ok),()=>toast(tr('Could not copy.','Não consegui copiar.')));
const alive=s=>s&&(s.st==='running'||s.st==='stopping'),active=p=>p.actions.map((a,i)=>procs[p.k+'#'+i]).filter(alive);

/* ---------- sidebar ---------- */
const VIEWS=[['all',['All','Todos'],()=>true],['starred',['Favorites','Favoritos'],p=>stars.has(p.k)],['running',['Running','Rodando'],p=>active(p).length>0],['start',['Can start','Para iniciar'],p=>p.actions.length>0],['space',['Space','Espaço'],p=>p.place!=='github']];
const ATTENTION=[['missing',['Folder not found','Pasta não encontrada'],p=>p.missing],['none',['No backup','Sem cópia'],p=>p.bk[0]==='none'],['pending',['Not pushed','Falta enviar'],p=>p.bk[0]==='pending'],['names',['New name','Nome novo'],p=>!!names[p.k]],['marks',['To remove','Para remover'],p=>marks.has(p.k)]];
/* Categories appear in the same order as in the list file. */
const cats=()=>[...new Set(PS.map(p=>p.cat))];
const findView=v=>[...VIEWS,...ATTENTION].find(x=>x[0]===v)||(v.startsWith('c:')?[v,v.slice(2),p=>p.cat===v.slice(2)]:VIEWS[0]);
function sidebar(){
  const item=(v,r,f,glyph)=>{const n=v==='space'?size(tally().sum):PS.filter(f).length;return el('button',{class:'nav','aria-current':String(v===view&&!$('q').value),onclick:()=>go(v)},el('span',{class:'glyph'},glyph),el('span',{class:'cut',title:say(r)},say(r)),el('span',{class:'num'},String(n)))};
  const busy=PS.some(p=>active(p).length),at=ATTENTION.filter(([,,f])=>PS.some(f));
  const glyph={missing:()=>badge(['missing','']),none:()=>badge(['none','']),pending:()=>badge(['pending','']),names:()=>ic('pencil'),marks:()=>ic('trash')};
  const focus=document.activeElement?.closest?.('#menu')?[...$('menu').querySelectorAll('.nav')].indexOf(document.activeElement):-1;
  $('menu').replaceChildren(...VIEWS.map(([v,r,f])=>item(v,r,f,v==='running'?(busy?el('i',{class:'pulse'}):badge(['thirdparty',''])):ic(v==='all'?'all':v==='space'?'disk':v==='starred'?'star':'play'))),
    el('h2',{},tr('Categories','Categorias')),...cats().map(c=>item('c:'+c,c,p=>p.cat===c,ic('folder'))),
    ...(at.length?[el('h2',{},tr('Attention','Atenção')),...at.map(([v,r,f])=>item(v,r,f,glyph[v]()))]:[]));
  if(focus>=0)$('menu').querySelectorAll('.nav')[focus]?.focus()}
function go(v){view=v;pref('view',v);if(v==='space')readDisks();$('q').value='';draw();$('list').scrollTop=0}

/* ---------- list ---------- */
const GR=[['here',''],['outside',['In other folders on this PC','Em outras pastas do PC']],['github',['Only on GitHub','Só no GitHub']]];
let version='';const setRoot=r=>GR[0][1]=['In '+r,'Em '+r];
const whereIs=p=>p.place==='outside'?(p.path.startsWith('\\\\')?'WSL':[...new Set([p.path.slice(0,2),p.path.split('\\').slice(-2,-1)[0]])].join(' ')):p.place==='github'?p.folder.split('/')[0]:'';
const icon=(p,g)=>{if(p.ic)return el('img',{class:'ic'+(g?' g':''),src:MID+p.ic,alt:'',loading:'lazy'});
  let h=0;for(const c of p.k)h=(h*31+c.charCodeAt(0))%360;const s=el('span',{class:'ic'+(g?' g':''),'aria-hidden':'true'},(p.name.match(/[\p{L}\p{N}]/u)||['?'])[0].toUpperCase());
  s.style.cssText=`background:oklch(.62 .07 ${h} / .2);color:color-mix(in srgb,oklch(.62 .1 ${h}) 65%,var(--text))`;return s};
function visible(){const q=norm($('q').value.trim()).split(/\s+/).filter(Boolean),f=findView(view)[2];
  const v=PS.filter(p=>q.length?q.every(x=>idx.get(p.k).includes(x)):f(p)&&(where==='all'||(where==='github')===(p.place==='github')));
  const nm=(a,b)=>a.name.localeCompare(b.name,loc());const s=reverse?-1:1,c=order==='size'?'bytes':'mod';
  /* Items without a date or a size always go last, in both directions. */
  v.sort(order==='name'?(a,b)=>s*nm(a,b):(a,b)=>!a[c]-!b[c]||s*((b[c]||0)-(a[c]||0))||nm(a,b));
  if(q.length)v.sort((a,b)=>norm(b.name).includes(q[0])-norm(a.name).includes(q[0]));return v}
const starred=p=>{const on=stars.has(p.k);return{'aria-pressed':String(on),'aria-label':tr('Favorite: ','Favorito: ')+p.name,title:on?tr('Remove from favorites','Tirar dos favoritos'):tr('Add to favorites','Adicionar aos favoritos')}};
function makeRow(p){const r=active(p),a=p.actions.findIndex(a=>!a.blocked);
  const bt=r.length?el('button',{class:'bt r',tabindex:-1,'aria-label':tr('Stop ','Parar ')+p.name,title:tr('Stop','Parar'),onclick:e=>{e.stopPropagation();r.forEach(s=>run('stop',{id:s.id}))}},svg(STOP,12,'solid')):a>=0?el('button',{class:'bt',tabindex:-1,'aria-label':`${p.actions[a].name}: ${p.name}`,title:p.actions[a].name,onclick:e=>{e.stopPropagation();openProject(p.k);launch(p,a)}},svg(PLAY,12,'solid')):el('span',{class:'vz'});
  const s=el('button',{class:'bt s',tabindex:-1,...starred(p),onclick:e=>{e.stopPropagation();star(p,!stars.has(p.k))}},ic('star'));
  return el('div',{class:'row'+(marks.has(p.k)?' m':''),role:'option',tabindex:'-1','data-k':p.k,'aria-selected':String(p.k===current),onclick:()=>openProject(p.k)},icon(p),el('span',{class:'n'},el('b',{},p.name),el('small',{},p.kind)),
    el('span',{class:'f'},bt,el('span',{class:'loc'},whereIs(p)),s,el('span',{class:'dt'},shortDate(p.mod)),el('span',{class:'tm'},size(p.bytes)),r.length?el('i',{class:'pulse',title:tr('Running','Rodando')}):badge(p.bk,true)))}
let shown=[];
function list(){
  const L=$('list'),scroll=L.scrollTop,focus=document.activeElement?.closest?.('.row')?.dataset.k,focusTile=document.activeElement?.closest?.('.tile')?.dataset.e,q=$('q').value.trim(),v=visible();
  const isSpace=view==='space'&&!q;L.setAttribute('role',isSpace?'region':'listbox');$('order').hidden=isSpace;
  if(isSpace){space(L);L.scrollTop=scroll;if(focusTile)[...L.querySelectorAll('.tile')].find(x=>x.dataset.e===focusTile)?.focus({preventScroll:true});return}
  $('title').textContent=q?tr('Results','Resultados'):say(findView(view)[1]);$('count').textContent=v.length;
  $('where').hidden=!!q;const out=[];shown=[];
  const bin=!q&&view==='marks'?PS.filter(p=>marks.has(p.k)&&p.place!=='github'&&!p.missing):[],gone=!q&&view==='missing'?PS.filter(p=>p.missing):[];
  if(bin.length)out.push(el('div',{class:'note bin'},el('p',{},tr('Nothing was deleted yet.','Nada foi apagado ainda.')),el('button',{class:'b x',onclick:()=>toBin(bin)},ic('trash'),bin.length===1?tr('Move to the Recycle Bin…','Mover para a Lixeira…'):tr(`Move all ${bin.length} to the Recycle Bin…`,`Mover os ${bin.length} para a Lixeira…`))));
  if(gone.length)out.push(el('div',{class:'note bin'},el('p',{},tr('These folders are no longer where the list says.','Estas pastas não estão mais onde a lista diz.')),el('button',{class:'b x',onclick:()=>offList(gone)},ic('x'),gone.length===1?tr('Take it off the list…','Tirar da lista…'):tr(`Take all ${gone.length} off the list…`,`Tirar os ${gone.length} da lista…`))));
  for(const[g,r]of GR){const x=v.filter(p=>p.place===g);if(!x.length)continue;const ab=!folded.has(g);
    out.push(el('button',{class:'group','aria-expanded':String(ab),onclick:()=>{ab?folded.add(g):folded.delete(g);list()}},ic('caret'),el('span',{class:'cut'},say(r)),el('span',{class:'num'},String(x.length))));
    if(ab)for(const p of x){shown.push(p.k);out.push(makeRow(p))}}
  if(!out.length)out.push(el('div',{class:'empty'},...(q?[el('b',{},tr('Nothing with that name','Nada com esse nome')),tr('Searched the name, description, folder and technology.','Procurei no nome, na descrição, na pasta e na tecnologia.')]:!PS.length?[el('b',{},tr('Your list is empty','Sua lista está vazia')),tr(`Omnia only shows what you put in ${file}. Save the file and the projects show up here right away.`,`O Omnia mostra só o que você colocar no ${file}. Salvou o arquivo, os projetos aparecem aqui na hora.`),el('div',{class:'pair'},el('button',{class:'b p',onclick:()=>run('open',{what:'list'})},tr('Open ','Abrir ')+file),el('button',{class:'b',onclick:()=>run('open',{what:'help'})},tr('How to edit','Como editar')))]:view==='running'?[el('b',{},tr('Nothing running','Nada rodando')),tr('Point at a project and click its start button.','Passe o mouse num projeto e clique no botão de iniciar.')]:view==='starred'&&!PS.some(p=>stars.has(p.k))?[el('b',{},tr('No favorites yet','Nenhum favorito ainda')),tr('Point at a project and click its star.','Passe o mouse num projeto e clique na estrela.')]:[el('b',{},tr('No projects here','Nenhum projeto aqui'))])));
  L.replaceChildren(...out);L.scrollTop=scroll;
  const t=[...L.querySelectorAll('.row')];(t.find(x=>x.dataset.k===(focus||current))||t[0])?.setAttribute('tabindex','0');
  if(focus)t.find(x=>x.dataset.k===focus)?.focus({preventScroll:true})}
const SENT={date:[['newest first','mais novo primeiro'],['oldest first','mais antigo primeiro']],name:[['A to Z','de A a Z'],['Z to A','de Z a A']],size:[['largest first','maior primeiro'],['smallest first','menor primeiro']]};
function segs(){const s=(i,ops,v,f,x)=>{const n=[...$(i).children].indexOf(document.activeElement);$(i).replaceChildren(...ops.map(([k,r])=>el('button',{'aria-pressed':String(k===v),onclick:()=>f(k),...(x?x(k,r):{})},r,x&&k===v&&ic(reverse?'up':'down'))));if(n>=0)$(i).children[n].focus()};
  s('where',[['all',tr('All','Tudo')],['pc',tr('On this PC','No PC')],['github','GitHub']],where,k=>{where=k;pref('where',k);draw()});
  s('order',[['date',tr('Date','Data')],['name',tr('Name','Nome')],['size',tr('Size','Tamanho')]],order,k=>{reverse=k===order&&!reverse;order=k;pref('order',k);pref('reverse',reverse?'1':'0');draw();$('list').scrollTop=0},
    (k,r)=>{const d=say(SENT[k][k===order&&reverse?1:0]),by=tr('Sort by ','Ordenar por ')+r.toLowerCase();return{'aria-label':by+', '+d,title:k===order?d[0].toUpperCase()+d.slice(1)+tr('. Click to reverse.','. Clique para inverter.'):by}})}
function draw(){sidebar();segs();list()}
const focusRow=k=>[...$('list').querySelectorAll('.row')].find(x=>x.dataset.k===k)?.focus();

/* ---------- space ---------- */
let measured=null,disks=[],byGenerated=false,allTiles=false;
/* A project can be inside another one: each file counts only once, in the innermost project. */
function tally(){if(measured)return measured;
  const pc=PS.filter(p=>p.place!=='github'&&p.bytes>0),path=new Map(pc.map(p=>[p.path.toLowerCase(),p])),x=new Map(pc.map(p=>[p.k,{p,b:p.bytes,g:Math.max(0,p.bytes-(p.own??p.bytes)),inside:0}]));
  for(const p of pc){let c=p.path.toLowerCase(),i;while((i=c.lastIndexOf('\\'))>2){c=c.slice(0,i);const parent=path.get(c);if(parent){const a=x.get(parent.k);a.b-=p.bytes;a.g-=Math.max(0,p.bytes-(p.own??p.bytes));a.inside++;break}}}
  const l=[...x.values()];for(const a of l){a.b=Math.max(0,a.b);a.g=Math.min(a.b,Math.max(0,a.g))}
  return measured={l,sum:l.reduce((s,a)=>s+a.b,0),gen:l.reduce((s,a)=>s+a.g,0)}}
async function readDisks(){const d=await call('disks').catch(()=>null);if(d){disks=d;if(view==='space')list()}}
const pct=(a,b)=>b>0?Math.max(a>0?.4:0,a/b*100)+'%':'0%';
const bar=(b,g,max)=>el('span',{class:'bar','aria-hidden':'true'},b-g>0&&el('i',{class:'own',style:'width:'+pct(b-g,max)}),g>0&&el('i',{class:'gen',style:'width:'+pct(g,max)}));
const parts=(b,g)=>[['own',tr('Project files','Arquivos do projeto'),b-g],['gen',tr('Dependencies and generated','Dependências e gerados'),g]];
function tip(e,t,f){const m=()=>{$('tip').replaceChildren(el('b',{},t),...f.map(([c,r,v])=>el('span',{},el('i',{class:c}),r,el('em',{},size(v)))));$('tip').hidden=false;const r=e.getBoundingClientRect(),d=$('tip').getBoundingClientRect();
    $('tip').style.left=Math.max(8,Math.min(r.right-d.width-12,innerWidth-d.width-8))+'px';$('tip').style.top=(r.bottom+d.height+8<innerHeight?r.bottom+2:r.top-d.height-2)+'px'};
  e.onmouseenter=m;e.onfocus=()=>e.matches(':focus-visible')&&m();e.onmouseleave=e.onblur=()=>$('tip').hidden=true;return e}
function space(L){shown=[];$('tip').hidden=true;const{l,sum,gen}=tally();$('title').textContent=tr('Space','Espaço');$('count').textContent='';$('where').hidden=true;
  const cat=new Map();for(const a of l){const c=cat.get(a.p.cat)||{b:0,g:0,n:0};c.b+=a.b;c.g+=a.g;c.n++;cat.set(a.p.cat,c)}
  const cs=[...cat].sort((a,b)=>b[1].b-a[1].b),val=a=>byGenerated?a.g:a.b,ps=l.filter(a=>val(a)>0).sort((a,b)=>val(b)-val(a)),mx=val(ps[0]||{b:1,g:1}),vis=allTiles?ps:ps.slice(0,20);
  const row=(e,i,n,s,b,g,m,f,t)=>tip(el('button',{class:'tile','data-e':e,'aria-current':String(e===current),'aria-label':`${n}: ${size(b)}, ${size(b-g)} ${tr('of project files and','de arquivos do projeto e')} ${size(g)} ${tr('of dependencies and generated files','de dependências e gerados')}`,onclick:f},i,el('span',{class:'n'},el('b',{},n),s&&el('small',{},s)),bar(byGenerated&&t?g:b,g,m),el('span',{class:'v'},size(byGenerated&&t?g:b))),n,parts(b,g));
  L.replaceChildren(el('div',{class:'space'},
    el('p',{class:'hero'},size(sum)),el('p',{class:'sub'},tr('in ','em ')+plural(l.length,...tr(['project','projects'],['projeto','projetos']))+tr(' on this PC',' neste PC')),
    el('div',{class:'bar big','aria-hidden':'true'},sum-gen>0&&el('i',{class:'own',style:'width:'+pct(sum-gen,sum)}),gen>0&&el('i',{class:'gen',style:'width:'+pct(gen,sum)})),
    el('div',{class:'leg'},parts(sum,gen).map(([c,r,v])=>el('span',{},el('i',{class:c}),r,el('b',{},size(v))))),
    disks.length>0&&[el('h3',{},tr('Disks','Discos')),el('div',{class:'disks'},disks.map(d=>{const u=d.total-d.free,pr=Math.min(u,l.filter(a=>a.p.path.slice(0,2).toUpperCase()===d.d).reduce((s,a)=>s+a.b,0));
      return el('div',{},el('p',{},el('b',{},d.d),el('span',{},size(d.free)+tr(' free of ',' livres de ')+size(d.total))),el('span',{class:'bar','aria-hidden':'true'},el('i',{class:'prj',style:'width:'+pct(pr,d.total)}),el('i',{class:'out',style:'width:'+pct(u-pr,d.total)})),el('p',{class:'leg'},el('span',{},el('i',{class:'prj'}),tr('Projects','Projetos'),el('b',{},size(pr))),el('span',{},el('i',{class:'out'}),tr('Everything else','Outras coisas'),el('b',{},size(u-pr)))))}))],
    el('h3',{},tr('Categories','Categorias')),cs.map(([c,a])=>row('c:'+c,ic('folder'),c,plural(a.n,...tr(['project','projects'],['projeto','projetos'])),a.b,a.g,cs[0][1].b,()=>{order='size';reverse=false;pref('order','size');pref('reverse','0');where='all';pref('where',where);go('c:'+c)})),
    el('div',{class:'heading'},el('h3',{},tr('Projects','Projetos')),el('div',{class:'seg',role:'group','aria-label':tr('Sort projects','Ordenar projetos')},[[false,tr('Size','Tamanho')],[true,tr('Generated only','Só gerados')]].map(([v,r])=>el('button',{'aria-pressed':String(byGenerated===v),onclick:()=>{byGenerated=v;list()}},r)))),
    vis.map(a=>row(a.p.k,icon(a.p),a.p.name,a.inside?tr('not counting ','sem contar ')+plural(a.inside,...tr(['project inside it','projects inside it'],['projeto que está dentro','projetos que estão dentro'])):whereIs(a.p)||a.p.cat,a.b,a.g,mx,()=>openProject(a.p.k),true)),
    ps.length>20&&el('button',{class:'b showall',onclick:()=>{allTiles=!allTiles;list()}},allTiles?tr('Show only the 20 largest','Mostrar só os 20 maiores'):tr('Show all ','Mostrar todos os ')+ps.length),
    el('p',{class:'footnote'},tr('Dependencies and generated files are node_modules, Unity’s Library, builds and caches. Almost all of it can be created again, but check the builds before deleting.','Dependências e gerados são node_modules, a Library do Unity, builds e caches. Quase tudo dá para criar de novo, mas confira os builds antes de apagar.'))))}

/* ---------- detail ---------- */
const project=k=>PS.find(p=>p.k===k);
async function openProject(k,focus){
  const fresh=k!==current;current=k;if(fresh){detail=null;tab=null}
  $('panes').classList.add('d');$('det').hidden=false;
  document.querySelectorAll('.row').forEach(x=>{const s=x.dataset.k===k;x.setAttribute('aria-selected',String(s));x.tabIndex=s?0:-1;if(s)x.scrollIntoView({block:'nearest'})});
  document.querySelectorAll('.tile').forEach(x=>x.setAttribute('aria-current',String(x.dataset.e===k)));
  if(focus)focusRow(k);if(fresh){show();$('det').scrollTop=0}
  const n=++requests,d=await call('detail',{k,check:true}).catch(()=>null);if(n===requests&&current===k){detail=d;tabs()}}
function closeProject(){const k=current;current=null;$('panes').classList.remove('d');$('det').hidden=true;$('det').replaceChildren();list();if(k)focusRow(k)}
function show(){const p=project(current),d=$('det');if(!p){if(current)closeProject();return}
  const L=[[tr('Backup','Cópia'),[badge(p.bk),p.bk[1],el('span',{},' · '+p.bk[2])]],
    p.remote&&[p.elsewhere?'Git':'GitHub',[p.web?el('a',{role:'link',tabindex:0,title:tr('Open on GitHub','Abrir no GitHub'),onclick:()=>getSelection().isCollapsed&&onGitHub(p),onkeydown:e=>{if(e.key==='Enter')onGitHub(p)}},p.remote):p.remote,p.branch&&el('span',{},' · '+p.branch)]],
    p.mod&&[p.place==='github'?tr('Last push','Último envio'):tr('Last edit','Última edição'),longDate(p.mod)],
    p.bytes!=null&&[tr('Size','Tamanho'),[size(p.bytes),p.files!=null&&el('span',{},' · '+plural(p.files,...tr(['file','files'],['arquivo','arquivos']))+(p.own!=null&&p.bytes-p.own>2e7?', '+size(p.own)+tr(' without dependencies',' sem dependências'):''))]],
    p.tech.length>0&&[tr('Built with','Feito com'),p.tech.join(', ')],
    p.place==='github'&&[tr('Visibility','Visibilidade'),[p.private?tr('Private','Privado'):tr('Public','Público'),(p.archived||p.fork)&&el('span',{},(p.archived?' · '+tr('archived','arquivado'):'')+(p.fork?' · '+tr('fork of another repository','cópia de outro repositório'):''))]],
    [p.place==='github'?tr('Address','Endereço'):tr('Folder','Pasta'),p.path],
    p.copies.length>0&&[tr('Also in','Também em'),p.copies.map(c=>el('div',{},c))]].filter(Boolean);
  d.replaceChildren(
    el('div',{class:'dt-top'},el('p',{},p.cat+' / '+p.folder),el('button',{class:'q s',id:'star',...starred(p),onclick:()=>star(p,!stars.has(p.k))},ic('star')),p.place!=='github'&&!p.missing&&el('button',{class:'q','aria-label':tr('More options','Mais opções'),'aria-haspopup':'menu',onclick:e=>options(p,e.currentTarget)},ic('more')),el('button',{class:'q','aria-label':tr('Close project','Fechar projeto'),title:tr('Close project (Esc)','Fechar projeto (Esc)'),onclick:closeProject},ic('sidebar'))),
    el('div',{class:'content'},el('div',{class:'head'},icon(p,true),el('div',{},el('h2',{},p.name),el('p',{},p.kind))),el('p',{class:'desc'},p.d),
      el('div',{class:'actions',id:'actions'}),el('div',{id:'notes'}),el('div',{id:'terms'}),
      p.img.length>0&&el('div',{class:'photos'},p.img.map((m,i)=>el('button',{'aria-label':tr('Enlarge image ','Ampliar imagem ')+(i+1),onclick:()=>{const im=$('photo').querySelector('img');im.src=MID+m;im.alt=p.name;$('photo').showModal()}},el('img',{src:MID+m,alt:''})))),
      el('dl',{},L.flatMap(([a,b])=>[el('dt',{},a),el('dd',{},b)])),el('div',{id:'tabs'})));
  actions();terminals();tabs()}
const onGitHub=p=>run('open',{k:p.k,what:'github'});
function actions(){const p=project(current),d=$('actions');if(!p||!d)return;const f=[],single=p.actions.length===1;
  p.actions.forEach((a,i)=>{const id=p.k+'#'+i,s=procs[id];
    if(alive(s)){if(s.url)f.push(el('button',{class:'b p',onclick:()=>run('open',{id})},ic('outside'),single?tr('Open in browser','Abrir no navegador'):tr('Open: ','Abrir: ')+a.name));
      f.push(el('button',{class:'b x',disabled:s.st==='stopping',onclick:()=>run('stop',{id})},svg(STOP,12,'solid'),s.st==='stopping'?tr('Stopping','Parando'):single?tr('Stop','Parar'):tr('Stop: ','Parar: ')+a.name))}
    else if(!p.missing)f.push(el('button',{class:'b'+(i?'':' p'),disabled:a.blocked,title:a.blocked?tr('A file needed to start is missing','Falta um arquivo para iniciar'):a.text,onclick:()=>launch(p,i)},svg(PLAY,12,'solid'),a.name))});
  if(p.missing)f.push(el('button',{class:'b x',onclick:()=>offList([p])},ic('x'),tr('Take off the list…','Tirar da lista…')),el('button',{class:'b',onclick:()=>run('open',{what:'list'})},ic('file'),tr('Open the list','Abrir a lista')));
  else f.push(p.place==='github'?el('button',{class:'b p',onclick:()=>run('open',{k:p.k})},ic('outside'),tr('Open on GitHub','Abrir no GitHub')):el('button',{class:'b',onclick:()=>run('open',{k:p.k})},ic('folder'),tr('Open folder','Abrir pasta')),
    el('button',{class:'b',title:p.path,onclick:()=>copy(p.path,tr('Copied.','Copiado.'))},ic('copy'),p.place==='github'?tr('Copy address','Copiar endereço'):tr('Copy path','Copiar caminho')),
    p.web&&el('button',{class:'b',title:p.web,onclick:()=>onGitHub(p)},ic('outside'),tr('Open on GitHub','Abrir no GitHub')));
  d.replaceChildren(...f.filter(Boolean));
  const hint=p.actions.map(a=>a.hint).filter(Boolean).join(' ')||p.note;
  $('notes').replaceChildren(...[hint&&el('p',{class:'hint'},hint),
    marks.has(p.k)&&el('div',{class:'note v'},el('p',{},tr('Marked for removal. Nothing was deleted yet.','Marcado para remover. Nada foi apagado ainda.')),el('button',{class:'b',onclick:()=>mark(p,false)},tr('Undo','Desfazer')),!p.missing&&el('button',{class:'b x',onclick:()=>toBin([p])},ic('trash'),tr('Recycle Bin…','Lixeira…'))),
    names[p.k]&&el('div',{class:'note'},el('p',{},tr(`New folder name: ${names[p.k]}. Not renamed yet.`,`Nome novo da pasta: ${names[p.k]}. Ainda não foi trocado.`)),el('button',{class:'b',onclick:()=>rename(p)},tr('Change','Mudar'))),
    p.secrets.length>0&&el('div',{class:'note a'},el('p',{},tr('Has passwords or keys that must not go to GitHub: ','Tem senhas ou chaves que não podem ir para o GitHub: ')+p.secrets.slice(0,4).join(', ')+(p.secrets.length>4?tr(' and others.',' e outros.'):'.')))].filter(Boolean))}
const NST={running:['Running','Rodando'],stopping:['Stopping','Parando'],stopped:['Stopped','Parado'],ended:['Finished','Terminou'],error:['Stopped with an error','Parou com erro']};
function terminals(){const p=project(current),t=$('terms');if(!p||!t)return;
  t.replaceChildren(...p.actions.map((a,i)=>{const s=procs[p.k+'#'+i];if(!s||s.program&&s.st!=='error')return'';const pre=el('pre',{tabindex:'0','aria-label':tr('Output of ','Saída de ')+a.name},s.log||'');requestAnimationFrame(()=>pre.scrollTop=1e9);
    return el('div',{class:'term','data-id':s.id},el('div',{},alive(s)?el('i',{class:'pulse'}):badge([s.st==='error'?'missing':'thirdparty','']),say(NST[s.st]),el('code',{},s.cmd)),pre)}).filter(Boolean))}
const tree=a=>el('ul',{},a.map(x=>{if(typeof x==='string')return el('li',{},el('span',{},ic('file'),x));if(x[1]===3)return el('li',{},el('span',{},el('em',{},tr(x[0]+' more','mais '+x[0]))));const[k,f]=x;
  if(Array.isArray(f)&&f.length)return el('li',{},el('details',{},el('summary',{},ic('side'),ic('folder'),k),tree(f)));
  return el('li',{},el('span',{},ic('folder'),k,f===1?el('em',{},tr('generated','gerada')):Array.isArray(f)?el('em',{},tr('empty','vazia')):''))}));
function tabs(){const c=$('tabs'),d=detail;if(!c)return;if(!d){c.replaceChildren();return}
  const op=[['file',tr('Files','Arquivos'),d.tree?.length>0&&(()=>el('div',{class:'tree'},tree(d.tree)))],['com','Commits',d.log?.length>0&&(()=>el('div',{class:'com'},d.log.flatMap(([a,t])=>[el('span',{},pt?a.split('-').reverse().join('/'):a),el('span',{},t)])))],['readme',d.readme?.[0],d.readme&&(()=>el('pre',{class:'readme'},d.readme[1]))]].filter(x=>x[2]);
  if(!op.length){c.replaceChildren();return}const s=op.find(x=>x[0]===tab)||op[0];
  c.replaceChildren(el('div',{class:'tabs',role:'tablist'},op.map(([k,r])=>el('button',{role:'tab','aria-selected':String(k===s[0]),onclick:()=>{tab=k;tabs();$('tabs').querySelector('[aria-selected=true]').focus()}},r))),el('div',{class:'tab',role:'tabpanel'},s[2]()))}
const launch=(p,i)=>run('start',{k:p.k,i});
const mark=(p,on)=>run('mark',{k:p.k,on});
const star=(p,on)=>run('star',{k:p.k,on});
function showStar(){const p=project(current);if(p&&$('star'))for(const[k,v]of Object.entries(starred(p)))$('star').setAttribute(k,v)}

/* ---------- menus and dialogs ---------- */
let pop=null;const hidePop=()=>{pop?.owner.setAttribute('aria-expanded','false');pop?.e.remove();pop=null};
function options(p,owner){if(pop){hidePop();return}const b=(i,r,f,c)=>el('button',{role:'menuitem',class:c,onclick:()=>{hidePop();f()}},ic(i),r),pc=p.place!=='github';
  const e=el('div',{class:'pop',role:'menu'},pc&&!['Third-party','Terceiros'].includes(p.cat)&&b('pencil',tr('Give the folder a new name','Dar um nome novo à pasta'),()=>rename(p)),pc&&b('trash',marks.has(p.k)?tr('Unmark for removal','Desmarcar para remover'):tr('Mark for removal','Marcar para remover'),()=>mark(p,!marks.has(p.k)),marks.has(p.k)?'':'x'));
  document.body.append(e);const r=owner.getBoundingClientRect();e.style.top=r.bottom+4+'px';e.style.left=Math.min(r.right-e.offsetWidth,innerWidth-e.offsetWidth-8)+'px';owner.setAttribute('aria-expanded','true');pop={e,owner};e.querySelector('button').focus();
  e.onkeydown=x=>{const l=[...e.children],i=l.indexOf(document.activeElement);if(x.key==='ArrowDown'||x.key==='ArrowUp'){x.preventDefault();l[(i+(x.key==='ArrowDown'?1:-1)+l.length)%l.length].focus()}else if(x.key==='Escape'){x.stopPropagation();hidePop();owner.focus()}}}
addEventListener('pointerdown',e=>{if(pop&&!pop.e.contains(e.target)&&!pop.owner.contains(e.target))hidePop()});
const dialog=(...f)=>{const d=$('dlg');d.replaceChildren(...f.flat().filter(Boolean));if(!d.open)d.showModal()};
const RES=/^(con|prn|aux|nul|com\d|lpt\d)(\..*)?$/i;
function nameError(p,n){if(!n)return'';if(/[<>:"/\\|?*]/.test(n))return tr('Windows does not accept these characters: ','O Windows não aceita estes caracteres: ')+'< > : " / \\ | ? *';if(/[. ]$/.test(n)||RES.test(n))return tr('Windows does not accept that name.','O Windows não aceita esse nome.');
  const o=PS.find(x=>x!==p&&x.place!=='github'&&x.cat===p.cat&&(names[x.k]||x.folder).toLowerCase()===n.toLowerCase());return o?tr('Already exists in ','Já existe em ')+`${p.cat}: ${o.name}.`:''}
function rename(p){const i=el('input',{class:'field','aria-label':tr('New folder name','Nome novo da pasta'),autocomplete:'off',spellcheck:'false',value:names[p.k]||p.sug||p.folder}),er=el('p',{class:'error',role:'alert'}),ok=el('button',{class:'b p',type:'submit'},tr('Save name','Guardar nome'));
  i.oninput=()=>{const e=nameError(p,i.value.trim());er.textContent=e;ok.disabled=!!e};
  dialog(el('form',{method:'dialog',onsubmit:()=>{const n=i.value.trim();run('name',{k:p.k,name:n===p.folder?'':n})}},el('h2',{},tr('New folder name','Nome novo da pasta')),el('p',{},tr(`Today it is called “${p.folder}”. The new name is only saved in Omnia. The folder is not renamed now.`,`Hoje se chama “${p.folder}”. O nome novo só fica guardado no Omnia. A pasta não é renomeada agora.`)),i,er,
    el('div',{class:'actions'},names[p.k]&&el('button',{class:'b x',type:'button',onclick:()=>{run('name',{k:p.k,name:''});$('dlg').close()}},tr('Clear name','Tirar nome')),el('button',{class:'b',type:'button',onclick:()=>$('dlg').close()},tr('Cancel','Cancelar')),ok)));i.oninput();i.select()}
/* Moves to the Recycle Bin only after showing exactly what goes. */
const item=(p,s,b)=>el('li',{},b&&badge(b),el('span',{},el('b',{},p.name),el('small',{},s)),p.bytes>0&&el('em',{},size(p.bytes)));
function toBin(ps){const one=ps.length===1,alone=ps.filter(p=>p.bk[0]==='none'||p.bk[0]==='pending').length,sum=ps.reduce((s,p)=>s+(p.bytes||0),0);
  const no=el('button',{class:'b',autofocus:true,onclick:()=>$('dlg').close()},tr('Cancel','Cancelar')),ok=el('button',{class:'b x',onclick:async()=>{no.disabled=ok.disabled=true;ok.lastChild.textContent=tr('Moving…','Movendo…');
    const name=new Map(ps.map(p=>[p.k,p])),r=await run('trash',{ks:ps.map(p=>p.k)});if(!r){$('dlg').close();return}
    if(r.moved.length)toast(r.moved.length===1?tr('1 project moved to the Recycle Bin.','1 projeto foi para a Lixeira.'):tr(`${r.moved.length} projects moved to the Recycle Bin.`,`${r.moved.length} projetos foram para a Lixeira.`));
    if(!r.failed.length){$('dlg').close();return}
    dialog(el('h2',{},tr('Some projects were not moved','Alguns projetos não foram movidos')),el('p',{},tr('They are still in the same place and in your list.','Continuam no mesmo lugar e na sua lista.')),el('ul',{class:'what'},r.failed.map(f=>item(name.get(f.k),f.error,['missing','']))),el('div',{class:'actions'},el('button',{class:'b p',autofocus:true,onclick:()=>$('dlg').close()},'OK')))}},ic('trash'),tr('Move to the Recycle Bin','Mover para a Lixeira'));
  dialog(el('h2',{},one?tr(`Move “${ps[0].name}” to the Recycle Bin?`,`Mover “${ps[0].name}” para a Lixeira?`):tr(`Move ${ps.length} projects to the Recycle Bin?`,`Mover ${ps.length} projetos para a Lixeira?`)),
    el('p',{},(sum?size(sum)+'. ':'')+(one?tr('The folder goes to the Windows Recycle Bin, where you can restore it, and the project leaves your list.','A pasta vai para a Lixeira do Windows, de onde dá para restaurar, e o projeto sai da sua lista.'):tr('The folders go to the Windows Recycle Bin, where you can restore them, and the projects leave your list.','As pastas vão para a Lixeira do Windows, de onde dá para restaurar, e os projetos saem da sua lista.'))),
    alone>0&&el('p',{class:'alone'},one?tr('It has work that exists only on this PC.','Tem trabalho que só existe neste PC.'):tr(`${alone} of them have work that exists only on this PC.`,`${alone} deles têm trabalho que só existe neste PC.`)),
    el('ul',{class:'what',tabindex:'0','aria-label':tr('Projects that will be moved','Projetos que vão ser movidos')},ps.map(p=>item(p,p.path,p.bk))),el('div',{class:'actions'},no,ok))}
/* For projects whose folder is gone: only the list changes. */
function offList(ps){const one=ps.length===1;
  dialog(el('h2',{},one?tr(`Take “${ps[0].name}” off the list?`,`Tirar “${ps[0].name}” da lista?`):tr(`Take ${ps.length} projects off the list?`,`Tirar ${ps.length} projetos da lista?`)),
    el('p',{},tr('No file is deleted. If the folder was only moved, or its disk is not connected, cancel and fix the path in the list.','Nenhum arquivo é apagado. Se a pasta só mudou de lugar, ou o disco dela está desconectado, cancele e corrija o endereço na lista.')),
    el('ul',{class:'what',tabindex:'0','aria-label':tr('Projects that will leave the list','Projetos que vão sair da lista')},ps.map(p=>item(p,p.path,p.bk))),
    el('div',{class:'actions'},el('button',{class:'b',autofocus:true,onclick:()=>$('dlg').close()},tr('Cancel','Cancelar')),el('button',{class:'b x',onclick:async e=>{e.currentTarget.disabled=true;const r=await run('unlist',{ks:ps.map(p=>p.k)});$('dlg').close();if(r)toast(one?tr('1 project left the list.','1 projeto saiu da lista.'):tr(`${ps.length} projects left the list.`,`${ps.length} projetos saíram da lista.`))}},tr('Take off the list','Tirar da lista'))))}
async function settings(){const c=await run('settings',{});if(!c)return;
  const op=(k,r,s)=>{const b=el('button',{class:'op',role:'switch','aria-checked':String(c[k]),onclick:async()=>{const n=await run('settings',{[k]:b.getAttribute('aria-checked')!=='true'});if(n)b.setAttribute('aria-checked',String(n[k]))}},el('span',{},r,el('small',{},s)),el('span',{class:'ch'},el('i')));return b};
  const lang=el('div',{class:'op'},el('span',{},tr('Language','Idioma'),el('small',{},tr('For the window, the tray and the messages.','Da janela, da bandeja e das mensagens.'))),el('span',{class:'seg',role:'group','aria-label':tr('Language','Idioma')},[['en','English'],['pt','Português']].map(([k,r])=>el('button',{lang:k,'aria-pressed':String(c.lang===k),onclick:async()=>{if(!await run('settings',{lang:k}))return;setLang(k);draw();showSync();if(current)show();await settings();$('dlg').querySelector(`[lang=${k}]`).focus()}},r))));
  dialog(el('h2',{},tr('Settings','Ajustes'),el('small',{class:'ver'},'Omnia '+version)),lang,op('tray',tr('Stay in the tray when closed','Continuar na bandeja ao fechar'),tr('The window is shut down and whatever is running goes on.','A tela é desligada e o que estiver rodando continua.')),op('windows',tr('Start with Windows','Abrir junto com o Windows'),tr('Starts straight in the tray, without a window.','Começa direto na bandeja, sem janela.')),
    el('div',{class:'op'},el('span',{},tr('Project list','Lista de projetos'),el('small',{},tr('Save the file and the screen changes right away.','Salvou o arquivo, a tela muda na hora.'))),el('button',{class:'b',onclick:()=>run('open',{what:'help'})},tr('How to edit','Como editar')),el('button',{class:'b',onclick:()=>run('open',{what:'list'})},tr('Open','Abrir'))),
    el('div',{class:'actions'},el('button',{class:'b x',onclick:quit},tr('Quit Omnia','Sair do Omnia')),el('button',{class:'b p',autofocus:true,onclick:()=>$('dlg').close()},tr('Done','Pronto'))))}
function quit(){const n=Object.values(procs).filter(s=>alive(s)&&!s.program).length;if(!n)return run('quit');
  dialog(el('h2',{},tr('Quit Omnia?','Sair do Omnia?')),el('p',{},n===1?tr('The project that is running will stop too.','O projeto que está rodando também vai parar.'):tr(`The ${n} projects that are running will stop too.`,`Os ${n} projetos que estão rodando também vão parar.`)),el('div',{class:'actions'},el('button',{class:'b',onclick:()=>$('dlg').close()},tr('Cancel','Cancelar')),el('button',{class:'b x',onclick:()=>run('quit')},tr('Quit and stop','Sair e parar'))))}
for(const i of['dlg','photo'])$(i).onclick=e=>{if(e.target===$(i)||i==='photo')$(i).close()};

/* ---------- reading status ---------- */
function showSync(){const s=sync,m=Math.round((Date.now()-s.at)/6e4);
  $('sync').textContent=s.reading?(s.total>1?tr(`Reading ${s.done} of ${s.total}`,`Lendo ${s.done} de ${s.total}`):tr('Reading the folder','Lendo a pasta')):!s.at?'':m<1?tr('Updated just now','Atualizado agora'):m<60?tr(`Updated ${m} min ago`,`Atualizado há ${m} min`):m<1440?tr(`Updated ${Math.round(m/60)} h ago`,`Atualizado há ${Math.round(m/60)} h`):tr('Updated on ','Atualizado em ')+shortDate(s.at);
  $('reload').disabled=!!s.reading;$('reload').style.opacity=s.reading?.4:'';
  const f=(t)=>el('div',{class:'banner',role:'alert'},el('p',{},t),el('button',{class:'b',onclick:()=>run('open',{what:'list'})},tr('Open ','Abrir ')+file)),av=s.warnings||[];
  $('banners').replaceChildren(...[s.error&&f(s.error+tr(' The screen shows the last good version.',' A tela mostra a última versão boa.')),!s.error&&av.length>0&&f(av[0]+(av.length>1?tr(` And ${plural(av.length-1,'more warning','more warnings')}.`,` E mais ${plural(av.length-1,'aviso','avisos')}.`):''))].filter(Boolean))}

/* ---------- connection with the app ---------- */
const buildIndex=()=>{idx=new Map(PS.map(p=>[p.k,norm([p.name,p.kind,p.d,p.path,p.cat,p.tech.join(' '),names[p.k]||''].join(' '))]))};
let pending=0;const drawSoon=()=>{if(!pending)pending=requestAnimationFrame(()=>{pending=0;draw()})};
const setProjects=d=>{const v=JSON.stringify(project(current));PS=d;measured=null;buildIndex();drawSoon();if(current&&JSON.stringify(project(current))!==v)show()};
const links=[on('projects',setProjects),on('root',r=>{setRoot(r);drawSoon()}),
 on('project',p=>{const i=PS.findIndex(x=>x.k===p.k);if(i<0||JSON.stringify(PS[i])===JSON.stringify(p))return;PS[i]=p;measured=null;buildIndex();drawSoon();if(p.k===current)show()}),
 on('detail',async k=>{if(k===current){const d=await call('detail',{k,check:false}).catch(()=>null);if(k===current){detail=d;tabs()}}}),
 on('sync',s=>{const finished=sync.reading&&!s.reading;sync=s;showSync();if(finished&&view==='space')readDisks()}),
 on('proc',p=>{procs[p.id]={log:'',...procs[p.id],...p};drawSoon();if(p.k===current){actions();terminals()}}),
 on('reset',id=>{if(procs[id])procs[id].log=''}),
 on('log',([id,t])=>{const s=procs[id];if(!s)return;s.log=(s.log+t).slice(-200000);const pre=document.querySelector(`.term[data-id="${CSS.escape(id)}"] pre`);
   if(pre){const f=pre.scrollHeight-pre.scrollTop-pre.clientHeight<40;if(pre.textContent.length>300000)pre.textContent=s.log;else pre.append(t);if(f)pre.scrollTop=1e9}}),
 on('names',n=>{names=n;buildIndex();drawSoon();actions()}),
 on('marked',m=>{marks=new Set(m);drawSoon();actions()}),
 on('starred',s=>{stars=new Set(s);drawSoon();showStar()})];
/* The labels that index.html has in English. */
let file='projects.json';
const LABELS=[['q','placeholder','Search','Buscar'],['q','aria-label','Search projects','Buscar projeto'],['menu','aria-label','Projects','Projetos'],['reload','aria-label','Read everything again','Ler tudo de novo'],['reload','title','Read everything again','Ler tudo de novo'],['cfg','aria-label','Settings','Ajustes'],['cfg','title','Settings','Ajustes'],
 ['where','aria-label','Where it is','Onde está'],['order','aria-label','Order','Ordem'],['mini','aria-label','Minimize','Minimizar'],['maxi','aria-label','Maximize or restore','Maximizar ou restaurar'],['close','aria-label','Close','Fechar'],['list','aria-label','Project list','Lista de projetos'],['det','aria-label','Open project','Projeto aberto']];
function setLang(l){pt=l==='pt';document.documentElement.lang=pt?'pt-BR':'en';for(const[i,a,...x]of LABELS)$(i).setAttribute(a,tr(...x))}
$('q').before(ic('search'));for(const[b,i]of[['reload','reload'],['cfg','cfg'],['mini','mini'],['maxi','maxi'],['close','x']])$(b).append(ic(i));
$('mini').onclick=()=>win.minimize();$('maxi').onclick=()=>win.toggleMaximize();$('close').onclick=()=>win.close();
$('cfg').onclick=settings;$('reload').onclick=()=>run('refresh');
$('q').oninput=()=>{sidebar();list();$('list').scrollTop=0};
$('q').onkeydown=e=>{if((e.key==='ArrowDown'||e.key==='Enter')&&shown.length){e.preventDefault();openProject(shown[0],true)}};
$('list').onkeydown=e=>{const l=e.target.closest('.row');if(!l||e.target!==l)return;const i=shown.indexOf(l.dataset.k),n={ArrowDown:i+1,ArrowUp:i-1,Home:0,End:shown.length-1}[e.key];
  if(n!==undefined){e.preventDefault();if(n<0)$('q').focus();else if(shown[n])current?openProject(shown[n],true):focusRow(shown[n])}else if(e.key==='Enter'||e.key===' '){e.preventDefault();openProject(l.dataset.k,true)}};
addEventListener('keydown',e=>{if((e.ctrlKey&&(e.key==='k'||e.key==='f'))||(e.key==='/'&&!/INPUT/.test(e.target.tagName))){e.preventDefault();if(!document.querySelector('dialog[open]')){$('q').focus();$('q').select()}}
  else if(e.key==='Escape'&&!document.querySelector('dialog[open]')){if(pop)hidePop();else if(document.activeElement===$('q')&&$('q').value){$('q').value='';draw()}else if(current)closeProject()}
  else if(e.key==='F5'||(e.ctrlKey&&e.key==='r')){e.preventDefault();run('refresh')}});
addEventListener('contextmenu',e=>{const l=e.target.closest('.row');if(!e.target.closest('input,pre,dd,.desc'))e.preventDefault();if(l){openProject(l.dataset.k)}});
addEventListener('focus',()=>{if(current)call('detail',{k:current,check:true}).catch(()=>{})});
setInterval(showSync,30000);
Promise.all(links).then(async()=>{const e=await call('state');PS=e.projects;procs=Object.fromEntries(e.procs.map(p=>[p.id,p]));names=e.names;version=e.version;$('ver').textContent='v'+version;setLang(e.lang);file=e.file||file;setRoot(e.root);marks=new Set(e.marked);stars=new Set(e.starred);sync=e.sync;
  if(!cats().includes(view.slice(2))&&findView(view)[0]!==view)view='all';measured=null;buildIndex();draw();showSync();if(view==='space')readDisks();document.documentElement.dataset.ready='1'}).catch(e=>toast(tr('Could not open the list: ','Não consegui abrir a lista: ')+e));
