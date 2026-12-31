'use strict';
const T=window.__TAURI__,pede=T.core.invoke,ouve=(e,f)=>T.event.listen(e,x=>f(x.payload)),jan=T.window.getCurrentWindow();
const $=i=>document.getElementById(i),MID='http://midia.localhost/';
const el=(t,a={},...f)=>{const e=document.createElement(t);for(const[k,v]of Object.entries(a))if(v!=null&&v!==false){if(k.startsWith('on'))e[k]=v;else if(k==='class')e.className=v;else e.setAttribute(k,v===true?'':v)}e.append(...f.flat(9).filter(x=>x!=null&&x!==false&&x!==''));return e};
const svg=(d,vb=16,c='i')=>{const s=document.createElementNS('http://www.w3.org/2000/svg','svg');s.setAttribute('viewBox',`0 0 ${vb} ${vb}`);s.setAttribute('class',c);s.setAttribute('aria-hidden','true');s.innerHTML=d;return s};
const I={
 busca:'<circle cx="7" cy="7" r="4.25"/><path d="M10.2 10.2 13.5 13.5"/>',todos:'<path d="M2.5 4h11M2.5 8h11M2.5 12h7"/>',play:'<path d="M5 3.2 12.4 8 5 12.8z"/>',
 pasta:'<path d="M2 4.5c0-.7.5-1.2 1.2-1.2h2.6l1.5 1.6h5.5c.7 0 1.2.5 1.2 1.2v5.4c0 .7-.5 1.2-1.2 1.2H3.2c-.7 0-1.2-.5-1.2-1.2z"/>',fora:'<path d="M6.5 3.5h-3v9h9v-3M9 3h4v4M13 3 7.5 8.5"/>',
 mais:'<path d="M3.5 8h.01M8 8h.01M12.5 8h.01" stroke-width="2.2"/>',x:'<path d="m4 4 8 8M12 4l-8 8"/>',seta:'<path d="m4 6 4 4 4-4"/>',lado:'<path d="m6 4 4 4-4 4"/>',arq:'<path d="M4 2.5h5l3 3v8H4zM9 2.5v3h3"/>',
 desce:'<path d="M8 3.5v9M4.5 9 8 12.5 11.5 9"/>',sobe:'<path d="M8 12.5v-9M4.5 7 8 3.5 11.5 7"/>',
 reler:'<path d="M13 8a5 5 0 1 1-1.5-3.6M13 2.5v2.7h-2.7"/>',cfg:'<path d="M2.5 5h6M12 5h1.5M2.5 11H4M7.5 11h6"/><circle cx="10.2" cy="5" r="1.6"/><circle cx="5.8" cy="11" r="1.6"/>',
 mini:'<path d="M4 8h8"/>',maxi:'<rect x="4" y="4" width="8" height="8" rx="1"/>',lapis:'<path d="M10.5 3 13 5.5 5.5 13H3v-2.5z"/>',lixo:'<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.3 4.5l.6 8.5h6.2l.6-8.5"/>',copia:'<rect x="5.5" y="5.5" width="7.5" height="7.5" rx="1.2"/><path d="M3 10.5V4.2C3 3.5 3.5 3 4.2 3h6.3"/>',
 disco:'<path d="M8 2.5A5.5 5.5 0 1 0 13.5 8H8z"/><path d="M10.5 2.6a5.5 5.5 0 0 1 2.9 2.9h-2.9z"/>',
 lateral:'<rect x="2.5" y="3" width="11" height="10" rx="1.8"/><path d="M9.5 3v10M5 6.5 6.5 8 5 9.5"/>'};
const ic=n=>svg(I[n]),PLAY='<path d="M2 1l9 5-9 5z"/>',STOP='<rect x="1.5" y="1.5" width="9" height="9" rx="1.5"/>';
/* Situação da cópia: a forma muda junto com a cor. */
const ST={sem:['var(--verm)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="2.1 2.1"/>'],
 falta:['var(--amb)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M7 3.7a3.3 3.3 0 0 1 0 6.6z" fill="currentColor"/>'],
 ok:['var(--verde)','<circle cx="7" cy="7" r="6.1" fill="currentColor"/><path d="m4.4 7.2 1.8 1.8 3.4-3.7" fill="none" stroke="var(--folha)" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>'],
 github:['var(--fraco)','<path d="M4 10.8a2.6 2.6 0 0 1-.2-5.2 3.4 3.4 0 0 1 6.5.7 2.3 2.3 0 0 1-.1 4.5z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>'],
 terceiro:['var(--fraco)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.4"/>'],
 sumiu:['var(--verm)','<circle cx="7" cy="7" r="5.4" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M7 4.2v3.3M7 9.6h.01" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>'],
 lendo:['var(--fraco)','<path d="M3 7h.01M7 7h.01M11 7h.01" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>']};
const sit=(b,t)=>{const[c,d]=ST[b[0]]||ST.terceiro,s=svg(d,14,'st');s.style.color=c;if(t){s.removeAttribute('aria-hidden');s.setAttribute('role','img');s.setAttribute('aria-label',b[1]);s.innerHTML=`<title>${b[1].replace(/[<&]/g,'')}</title>`+d}return s};
/* Mesma conta do Explorer: 1 GB = 1024 MB. */
const tam=b=>{if(b==null)return'';let i=0;b/=1024;while(b>=1000&&i<3){b/=1024;i++}return (b||i?Math.max(b,i?.1:1):0).toLocaleString('pt-BR',{maximumFractionDigits:i>1&&b<100?1:0})+' '+['KB','MB','GB','TB'][i]};
const data=m=>new Date(m).toLocaleDateString('pt-BR',{day:'numeric',month:'long',year:'numeric'});
const curta=m=>{if(!m)return'';const d=new Date(m);return d.toLocaleDateString('pt-BR',d.getFullYear()===new Date().getFullYear()?{day:'numeric',month:'short'}:{month:'short',year:'numeric'}).replace(/\.| de(?= )/g,'')};
const norm=s=>s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
const plural=(n,a,b)=>`${n.toLocaleString('pt-BR')} ${n===1?a:b}`;

let PS=[],procs={},nomes={},marc=new Set(),sinc={},atual=null,detalhe=null,aba=null,nPedido=0,idx=new Map();
const pref=(k,v)=>{try{if(v===undefined)return localStorage.getItem(k);localStorage.setItem(k,v)}catch{return null}};
let vista=pref('vista')||'todos',lugar=pref('lugar')||'tudo',ordem=pref('ordem')||'data',inverte=pref('inverte')==='1';
const fechados=new Set();

const avisa=t=>{const m=$('msg');m.textContent=t;m.hidden=false;clearTimeout(avisa.t);avisa.t=setTimeout(()=>m.hidden=true,4000)};
const faz=async(c,a)=>{try{return await pede(c,a)??true}catch(e){avisa(String(e));return null}};
const copia=(t,ok)=>navigator.clipboard.writeText(t).then(()=>avisa(ok),()=>avisa('Não consegui copiar.'));
const vivo=s=>s&&(s.st==='rodando'||s.st==='parando'),doP=p=>p.acoes.map((a,i)=>procs[p.k+'#'+i]).filter(vivo);

/* ---------- lateral ---------- */
const VISTAS=[['todos','Todos',()=>true],['rodando','Rodando',p=>doP(p).length>0],['iniciar','Para iniciar',p=>p.acoes.length>0],['espaco','Espaço',p=>p.onde!=='github']];
const ATENCAO=[['sumiu','Pasta não encontrada',p=>p.sumiu],['sem','Sem cópia',p=>p.bk[0]==='sem'],['falta','Falta enviar',p=>p.bk[0]==='falta'],['nomes','Nome novo',p=>!!nomes[p.k]],['marc','Para remover',p=>marc.has(p.k)]];
/* As categorias aparecem na ordem em que estão no projetos.json. */
const cats=()=>[...new Set(PS.map(p=>p.cat))];
const acha=v=>[...VISTAS,...ATENCAO].find(x=>x[0]===v)||(v.startsWith('c:')?[v,v.slice(2),p=>p.cat===v.slice(2)]:VISTAS[0]);
function lateral(){
  const it=(v,r,f,cor)=>{const n=v==='espaco'?tam(conta().soma):PS.filter(f).length;return el('button',{class:'nav','aria-current':String(v===vista&&!$('q').value),onclick:()=>vai(v)},el('span',{class:'cor'},cor),r,el('span',{class:'num'},String(n)))};
  const roda=PS.some(p=>doP(p).length),at=ATENCAO.filter(([,,f])=>PS.some(f));
  const cor={sumiu:()=>sit(['sumiu','']),sem:()=>sit(['sem','']),falta:()=>sit(['falta','']),nomes:()=>ic('lapis'),marc:()=>ic('lixo')};
  const foco=document.activeElement?.closest?.('#menu')?[...$('menu').querySelectorAll('.nav')].indexOf(document.activeElement):-1;
  $('menu').replaceChildren(...VISTAS.map(([v,r,f])=>it(v,r,f,v==='rodando'?(roda?el('i',{class:'pulsa'}):sit(['terceiro',''])):ic(v==='todos'?'todos':v==='espaco'?'disco':'play'))),
    el('h2',{},'Categorias'),...cats().map(c=>it('c:'+c,c,p=>p.cat===c,ic('pasta'))),
    ...(at.length?[el('h2',{},'Atenção'),...at.map(([v,r,f])=>it(v,r,f,cor[v]()))]:[]));
  if(foco>=0)$('menu').querySelectorAll('.nav')[foco]?.focus()}
function vai(v){vista=v;pref('vista',v);if(v==='espaco')leDiscos();$('q').value='';desenha();$('lista').scrollTop=0}

/* ---------- lista ---------- */
const GR=[['aqui','Nesta pasta'],['fora','Em outras pastas do PC'],['github','Só no GitHub']];
let versao='';const poeRaiz=r=>GR[0][1]='Em '+r;
const ondeE=p=>p.onde==='fora'?(p.cam.startsWith('\\\\')?'WSL':[...new Set([p.cam.slice(0,2),p.cam.split('\\').slice(-2,-1)[0]])].join(' ')):p.onde==='github'?p.pasta.split('/')[0]:'';
const icone=(p,g)=>{if(p.ic)return el('img',{class:'ic'+(g?' g':''),src:MID+p.ic,alt:'',loading:'lazy'});
  let h=0;for(const c of p.k)h=(h*31+c.charCodeAt(0))%360;const s=el('span',{class:'ic'+(g?' g':''),'aria-hidden':'true'},(p.nome.match(/[\p{L}\p{N}]/u)||['?'])[0].toUpperCase());
  s.style.cssText=`background:oklch(.62 .07 ${h} / .2);color:color-mix(in srgb,oklch(.62 .1 ${h}) 65%,var(--texto))`;return s};
function visiveis(){const q=norm($('q').value.trim()).split(/\s+/).filter(Boolean),f=acha(vista)[2];
  const v=PS.filter(p=>q.length?q.every(x=>idx.get(p.k).includes(x)):f(p)&&(lugar==='tudo'||(lugar==='github')===(p.onde==='github')));
  const nm=(a,b)=>a.nome.localeCompare(b.nome,'pt-BR');const s=inverte?-1:1,c=ordem==='tam'?'bytes':'mod';
  /* Sem data ou sem tamanho fica sempre no fim, nos dois sentidos. */
  v.sort(ordem==='nome'?(a,b)=>s*nm(a,b):(a,b)=>!a[c]-!b[c]||s*((b[c]||0)-(a[c]||0))||nm(a,b));
  if(q.length)v.sort((a,b)=>norm(b.nome).includes(q[0])-norm(a.nome).includes(q[0]));return v}
function linha(p){const r=doP(p),a=p.acoes.findIndex(a=>!a.falta);
  const bt=r.length?el('button',{class:'bt r',tabindex:-1,'aria-label':'Parar '+p.nome,title:'Parar',onclick:e=>{e.stopPropagation();r.forEach(s=>faz('parar',{id:s.id}))}},svg(STOP,12,'cheio')):a>=0?el('button',{class:'bt',tabindex:-1,'aria-label':`${p.acoes[a].nome}: ${p.nome}`,title:p.acoes[a].nome,onclick:e=>{e.stopPropagation();abre(p.k);toca(p,a)}},svg(PLAY,12,'cheio')):el('span',{class:'vz'});
  return el('div',{class:'lin'+(marc.has(p.k)?' m':''),role:'option',tabindex:'-1','data-k':p.k,'aria-selected':String(p.k===atual),onclick:()=>abre(p.k)},icone(p),el('span',{class:'n'},el('b',{},p.nome),el('small',{},p.tipo)),
    el('span',{class:'f'},bt,el('span',{class:'lug'},ondeE(p)),el('span',{class:'dt'},curta(p.mod)),el('span',{class:'tm'},tam(p.bytes)),r.length?el('i',{class:'pulsa',title:'Rodando'}):sit(p.bk,true)))}
let vistos=[];
function lista(){
  const L=$('lista'),rol=L.scrollTop,foco=document.activeElement?.closest?.('.lin')?.dataset.k,focoE=document.activeElement?.closest?.('.esl')?.dataset.e,q=$('q').value.trim(),v=visiveis();
  const esp=vista==='espaco'&&!q;L.setAttribute('role',esp?'region':'listbox');$('ordem').hidden=esp;
  if(esp){espaco(L);L.scrollTop=rol;if(focoE)[...L.querySelectorAll('.esl')].find(x=>x.dataset.e===focoE)?.focus({preventScroll:true});return}
  $('tit').textContent=q?'Resultados':acha(vista)[1];$('qtd').textContent=v.length;
  $('lugar').hidden=!!q;const out=[];vistos=[];
  for(const[g,r]of GR){const x=v.filter(p=>p.onde===g);if(!x.length)continue;const ab=!fechados.has(g);
    out.push(el('button',{class:'grupo','aria-expanded':String(ab),onclick:()=>{ab?fechados.add(g):fechados.delete(g);lista()}},ic('seta'),r,el('span',{class:'num'},String(x.length))));
    if(ab)for(const p of x){vistos.push(p.k);out.push(linha(p))}}
  if(!out.length)out.push(el('div',{class:'vazio'},...(q?[el('b',{},'Nada com esse nome'),'Procurei no nome, na descrição, na pasta e na tecnologia.']:!PS.length?[el('b',{},'Sua lista está vazia'),'O Omnia mostra só o que você colocar no projetos.json. Salvou o arquivo, os projetos aparecem aqui na hora.',el('div',{class:'dois'},el('button',{class:'b p',onclick:()=>faz('abrir',{oque:'lista'})},'Abrir projetos.json'),el('button',{class:'b',onclick:()=>faz('abrir',{oque:'ajuda'})},'Como editar'))]:vista==='rodando'?[el('b',{},'Nada rodando'),'Passe o mouse num projeto e clique no botão de iniciar.']:[el('b',{},'Nenhum projeto aqui')])));
  L.replaceChildren(...out);L.scrollTop=rol;
  const t=[...L.querySelectorAll('.lin')];(t.find(x=>x.dataset.k===(foco||atual))||t[0])?.setAttribute('tabindex','0');
  if(foco)t.find(x=>x.dataset.k===foco)?.focus({preventScroll:true})}
const SENT={data:['mais novo primeiro','mais antigo primeiro'],nome:['de A a Z','de Z a A'],tam:['maior primeiro','menor primeiro']};
function segs(){const s=(i,ops,v,f,x)=>{const n=[...$(i).children].indexOf(document.activeElement);$(i).replaceChildren(...ops.map(([k,r])=>el('button',{'aria-pressed':String(k===v),onclick:()=>f(k),...(x?x(k,r):{})},r,x&&k===v&&ic(inverte?'sobe':'desce'))));if(n>=0)$(i).children[n].focus()};
  s('lugar',[['tudo','Tudo'],['pc','No PC'],['github','GitHub']],lugar,k=>{lugar=k;pref('lugar',k);desenha()});
  s('ordem',[['data','Data'],['nome','Nome'],['tam','Tamanho']],ordem,k=>{inverte=k===ordem&&!inverte;ordem=k;pref('ordem',k);pref('inverte',inverte?'1':'0');desenha();$('lista').scrollTop=0},
    (k,r)=>{const d=SENT[k][k===ordem&&inverte?1:0];return{'aria-label':`Ordenar por ${r.toLowerCase()}, ${d}`,title:k===ordem?`${d[0].toUpperCase()+d.slice(1)}. Clique para inverter.`:`Ordenar por ${r.toLowerCase()}`}})}
function desenha(){lateral();segs();lista()}
const focaLin=k=>[...$('lista').querySelectorAll('.lin')].find(x=>x.dataset.k===k)?.focus();

/* ---------- espaço ---------- */
let medido=null,discos=[],porGerado=false,todosEsp=false;
/* Um projeto pode estar dentro de outro: cada arquivo conta uma vez só, no projeto mais de dentro. */
function conta(){if(medido)return medido;
  const pc=PS.filter(p=>p.onde!=='github'&&p.bytes>0),cam=new Map(pc.map(p=>[p.cam.toLowerCase(),p])),x=new Map(pc.map(p=>[p.k,{p,b:p.bytes,g:Math.max(0,p.bytes-(p.prop??p.bytes)),dentro:0}]));
  for(const p of pc){let c=p.cam.toLowerCase(),i;while((i=c.lastIndexOf('\\'))>2){c=c.slice(0,i);const pai=cam.get(c);if(pai){const a=x.get(pai.k);a.b-=p.bytes;a.g-=Math.max(0,p.bytes-(p.prop??p.bytes));a.dentro++;break}}}
  const l=[...x.values()];for(const a of l){a.b=Math.max(0,a.b);a.g=Math.min(a.b,Math.max(0,a.g))}
  return medido={l,soma:l.reduce((s,a)=>s+a.b,0),ger:l.reduce((s,a)=>s+a.g,0)}}
async function leDiscos(){const d=await pede('discos').catch(()=>null);if(d){discos=d;if(vista==='espaco')lista()}}
const pct=(a,b)=>b>0?Math.max(a>0?.4:0,a/b*100)+'%':'0%';
const barra=(b,g,max)=>el('span',{class:'bar','aria-hidden':'true'},b-g>0&&el('i',{class:'seu',style:'width:'+pct(b-g,max)}),g>0&&el('i',{class:'ger',style:'width:'+pct(g,max)}));
const partes=(b,g)=>[['seu','Arquivos do projeto',b-g],['ger','Dependências e gerados',g]];
function dica(e,t,f){const m=()=>{$('dica').replaceChildren(el('b',{},t),...f.map(([c,r,v])=>el('span',{},el('i',{class:c}),r,el('em',{},tam(v)))));$('dica').hidden=false;const r=e.getBoundingClientRect(),d=$('dica').getBoundingClientRect();
    $('dica').style.left=Math.max(8,Math.min(r.right-d.width-12,innerWidth-d.width-8))+'px';$('dica').style.top=(r.bottom+d.height+8<innerHeight?r.bottom+2:r.top-d.height-2)+'px'};
  e.onmouseenter=m;e.onfocus=()=>e.matches(':focus-visible')&&m();e.onmouseleave=e.onblur=()=>$('dica').hidden=true;return e}
function espaco(L){vistos=[];$('dica').hidden=true;const{l,soma,ger}=conta();$('tit').textContent='Espaço';$('qtd').textContent='';$('lugar').hidden=true;
  const cat=new Map();for(const a of l){const c=cat.get(a.p.cat)||{b:0,g:0,n:0};c.b+=a.b;c.g+=a.g;c.n++;cat.set(a.p.cat,c)}
  const cs=[...cat].sort((a,b)=>b[1].b-a[1].b),val=a=>porGerado?a.g:a.b,ps=l.filter(a=>val(a)>0).sort((a,b)=>val(b)-val(a)),mx=val(ps[0]||{b:1,g:1}),vis=todosEsp?ps:ps.slice(0,20);
  const lin=(e,i,n,s,b,g,m,f,t)=>dica(el('button',{class:'esl','data-e':e,'aria-current':String(e===atual),'aria-label':`${n}: ${tam(b)}, ${tam(b-g)} de arquivos do projeto e ${tam(g)} de dependências e gerados`,onclick:f},i,el('span',{class:'n'},el('b',{},n),s&&el('small',{},s)),barra(porGerado&&t?g:b,g,m),el('span',{class:'v'},tam(porGerado&&t?g:b))),n,partes(b,g));
  L.replaceChildren(el('div',{class:'espaco'},
    el('p',{class:'heroi'},tam(soma)),el('p',{class:'sub'},`em ${plural(l.length,'projeto','projetos')} neste PC`),
    el('div',{class:'bar grande','aria-hidden':'true'},soma-ger>0&&el('i',{class:'seu',style:'width:'+pct(soma-ger,soma)}),ger>0&&el('i',{class:'ger',style:'width:'+pct(ger,soma)})),
    el('div',{class:'leg'},partes(soma,ger).map(([c,r,v])=>el('span',{},el('i',{class:c}),r,el('b',{},tam(v))))),
    discos.length>0&&[el('h3',{},'Discos'),el('div',{class:'discos'},discos.map(d=>{const u=d.total-d.livre,pr=Math.min(u,l.filter(a=>a.p.cam.slice(0,2).toUpperCase()===d.d).reduce((s,a)=>s+a.b,0));
      return el('div',{},el('p',{},el('b',{},d.d),el('span',{},`${tam(d.livre)} livres de ${tam(d.total)}`)),el('span',{class:'bar','aria-hidden':'true'},el('i',{class:'prj',style:'width:'+pct(pr,d.total)}),el('i',{class:'out',style:'width:'+pct(u-pr,d.total)})),el('p',{class:'leg'},el('span',{},el('i',{class:'prj'}),'Projetos',el('b',{},tam(pr))),el('span',{},el('i',{class:'out'}),'Outras coisas',el('b',{},tam(u-pr)))))}))],
    el('h3',{},'Categorias'),cs.map(([c,a])=>lin('c:'+c,ic('pasta'),c,plural(a.n,'projeto','projetos'),a.b,a.g,cs[0][1].b,()=>{ordem='tam';inverte=false;pref('ordem','tam');pref('inverte','0');lugar='tudo';pref('lugar',lugar);vai('c:'+c)})),
    el('div',{class:'cabe'},el('h3',{},'Projetos'),el('div',{class:'seg',role:'group','aria-label':'Ordenar projetos'},[[false,'Tamanho'],[true,'Só gerados']].map(([v,r])=>el('button',{'aria-pressed':String(porGerado===v),onclick:()=>{porGerado=v;lista()}},r)))),
    vis.map(a=>lin(a.p.k,icone(a.p),a.p.nome,a.dentro?`sem contar ${plural(a.dentro,'projeto que está','projetos que estão')} dentro`:ondeE(a.p)||a.p.cat,a.b,a.g,mx,()=>abre(a.p.k),true)),
    ps.length>20&&el('button',{class:'b tdo',onclick:()=>{todosEsp=!todosEsp;lista()}},todosEsp?'Mostrar só os 20 maiores':`Mostrar todos os ${ps.length}`),
    el('p',{class:'pes'},'Dependências e gerados são node_modules, a Library do Unity, builds e caches. Quase tudo dá para criar de novo, mas confira os builds antes de apagar.')))}

/* ---------- detalhe ---------- */
const acha1=k=>PS.find(p=>p.k===k);
async function abre(k,foco){
  const novo=k!==atual;atual=k;if(novo){detalhe=null;aba=null}
  $('corpo').classList.add('d');$('det').hidden=false;
  document.querySelectorAll('.lin').forEach(x=>{const s=x.dataset.k===k;x.setAttribute('aria-selected',String(s));x.tabIndex=s?0:-1;if(s)x.scrollIntoView({block:'nearest'})});
  document.querySelectorAll('.esl').forEach(x=>x.setAttribute('aria-current',String(x.dataset.e===k)));
  if(foco)focaLin(k);if(novo){mostra();$('det').scrollTop=0}
  const n=++nPedido,d=await pede('detalhe',{k,conferir:true}).catch(()=>null);if(n===nPedido&&atual===k){detalhe=d;abas()}}
function fecha(){const k=atual;atual=null;$('corpo').classList.remove('d');$('det').hidden=true;$('det').replaceChildren();lista();if(k)focaLin(k)}
function mostra(){const p=acha1(atual),d=$('det');if(!p){if(atual)fecha();return}
  const L=[['Cópia',[sit(p.bk),p.bk[1],el('span',{},' · '+p.bk[2])]],
    p.remoto&&['GitHub',[p.remoto,p.branch&&el('span',{},' · '+p.branch)]],
    p.mod&&[p.onde==='github'?'Último envio':'Última edição',data(p.mod)],
    p.bytes!=null&&['Tamanho',[tam(p.bytes),p.arquivos!=null&&el('span',{},' · '+plural(p.arquivos,'arquivo','arquivos')+(p.prop!=null&&p.bytes-p.prop>2e7?`, ${tam(p.prop)} sem dependências`:''))]],
    p.tec.length>0&&['Feito com',p.tec.join(', ')],
    p.onde==='github'&&['Visibilidade',[p.privado?'Privado':'Público',(p.arquivado||p.copiado)&&el('span',{},(p.arquivado?' · arquivado':'')+(p.copiado?' · cópia de outro repositório':''))]],
    [p.onde==='github'?'Endereço':'Pasta',p.cam],
    p.copias.length>0&&['Também em',p.copias.map(c=>el('div',{},c))]].filter(Boolean);
  d.replaceChildren(
    el('div',{class:'dt-topo'},el('p',{},p.cat+' / '+p.pasta),el('button',{class:'q','aria-label':'Mais opções','aria-haspopup':'menu',onclick:e=>opcoes(p,e.currentTarget)},ic('mais')),el('button',{class:'q','aria-label':'Fechar projeto',title:'Fechar projeto (Esc)',onclick:fecha},ic('lateral'))),
    el('div',{class:'miolo'},el('div',{class:'cab'},icone(p,true),el('div',{},el('h2',{},p.nome),el('p',{},p.tipo))),el('p',{class:'desc'},p.d),
      el('div',{class:'acoes',id:'acoes'}),el('div',{id:'notas'}),el('div',{id:'terms'}),
      p.img.length>0&&el('div',{class:'fotos'},p.img.map((m,i)=>el('button',{'aria-label':`Ampliar imagem ${i+1}`,onclick:()=>{const im=$('foto').querySelector('img');im.src=MID+m;im.alt=p.nome;$('foto').showModal()}},el('img',{src:MID+m,alt:''})))),
      el('dl',{},L.flatMap(([a,b])=>[el('dt',{},a),el('dd',{},b)])),el('div',{id:'abas'})));
  acoes();terminais();abas()}
function acoes(){const p=acha1(atual),d=$('acoes');if(!p||!d)return;const f=[],um=p.acoes.length===1;
  p.acoes.forEach((a,i)=>{const id=p.k+'#'+i,s=procs[id];
    if(vivo(s)){if(s.url)f.push(el('button',{class:'b p',onclick:()=>faz('abrir',{id})},ic('fora'),um?'Abrir no navegador':'Abrir: '+a.nome));
      f.push(el('button',{class:'b x',disabled:s.st==='parando',onclick:()=>faz('parar',{id})},svg(STOP,12,'cheio'),s.st==='parando'?'Parando':um?'Parar':'Parar: '+a.nome))}
    else f.push(el('button',{class:'b'+(i?'':' p'),disabled:a.falta,title:a.falta?'Falta um arquivo para iniciar':a.texto,onclick:()=>toca(p,i)},svg(PLAY,12,'cheio'),a.nome))});
  f.push(p.onde==='github'?el('button',{class:'b p',onclick:()=>faz('abrir',{k:p.k})},ic('fora'),'Abrir no GitHub'):el('button',{class:'b',disabled:p.sumiu,onclick:()=>faz('abrir',{k:p.k})},ic('pasta'),'Abrir pasta'));
  d.replaceChildren(...f);
  const obs=p.acoes.map(a=>a.obs).filter(Boolean).join(' ')||p.nota;
  $('notas').replaceChildren(...[obs&&el('p',{class:'obs'},obs),
    marc.has(p.k)&&el('div',{class:'nota v'},el('p',{},'Marcado para remover. Nada foi apagado.'),el('button',{class:'b',onclick:()=>marca(p,false)},'Desfazer')),
    nomes[p.k]&&el('div',{class:'nota'},el('p',{},`Nome novo da pasta: ${nomes[p.k]}. Ainda não foi trocado.`),el('button',{class:'b',onclick:()=>renomeia(p)},'Mudar')),
    p.seg.length>0&&el('div',{class:'nota a'},el('p',{},'Tem senhas ou chaves que não podem ir para o GitHub: '+p.seg.slice(0,4).join(', ')+(p.seg.length>4?' e outros.':'.')))].filter(Boolean))}
const NST={rodando:'Rodando',parando:'Parando',parado:'Parado',encerrado:'Terminou',erro:'Parou com erro'};
function terminais(){const p=acha1(atual),t=$('terms');if(!p||!t)return;
  t.replaceChildren(...p.acoes.map((a,i)=>{const s=procs[p.k+'#'+i];if(!s||s.programa&&s.st!=='erro')return'';const pre=el('pre',{tabindex:'0','aria-label':'Saída de '+a.nome},s.log||'');requestAnimationFrame(()=>pre.scrollTop=1e9);
    return el('div',{class:'term','data-id':s.id},el('div',{},vivo(s)?el('i',{class:'pulsa'}):sit([s.st==='erro'?'sumiu':'terceiro','']),NST[s.st],el('code',{},s.cmd)),pre)}).filter(Boolean))}
const arv=a=>el('ul',{},a.map(x=>{if(typeof x==='string')return el('li',{},el('span',{},ic('arq'),x));const[k,f]=x;
  if(Array.isArray(f)&&f.length)return el('li',{},el('details',{},el('summary',{},ic('lado'),ic('pasta'),k),arv(f)));
  return el('li',{},el('span',{},f!==3&&ic('pasta'),f===3?el('em',{},k):k,f===1?el('em',{},'gerada'):Array.isArray(f)?el('em',{},'vazia'):''))}));
function abas(){const c=$('abas'),d=detalhe;if(!c)return;if(!d){c.replaceChildren();return}
  const op=[['arq','Arquivos',d.arv?.length>0&&(()=>el('div',{class:'arv'},arv(d.arv)))],['com','Commits',d.log?.length>0&&(()=>el('div',{class:'com'},d.log.flatMap(([a,t])=>[el('span',{},a.split('-').reverse().join('/')),el('span',{},t)])))],['leia',d.rm?.[0],d.rm&&(()=>el('pre',{class:'leia'},d.rm[1]))]].filter(x=>x[2]);
  if(!op.length){c.replaceChildren();return}const s=op.find(x=>x[0]===aba)||op[0];
  c.replaceChildren(el('div',{class:'abas',role:'tablist'},op.map(([k,r])=>el('button',{role:'tab','aria-selected':String(k===s[0]),onclick:()=>{aba=k;abas();$('abas').querySelector('[aria-selected=true]').focus()}},r))),el('div',{class:'aba',role:'tabpanel'},s[2]()))}
const toca=(p,i)=>faz('iniciar',{k:p.k,i});
const marca=(p,on)=>faz('marcar',{k:p.k,on});

/* ---------- menus e janelas ---------- */
let pop=null;const some=()=>{pop?.dono.setAttribute('aria-expanded','false');pop?.e.remove();pop=null};
function opcoes(p,dono){if(pop){some();return}const b=(i,r,f,c)=>el('button',{role:'menuitem',class:c,onclick:()=>{some();f()}},ic(i),r),pc=p.onde!=='github';
  const e=el('div',{class:'pop',role:'menu'},pc&&p.cat!=='Terceiros'&&b('lapis','Dar um nome novo à pasta',()=>renomeia(p)),b('copia',pc?'Copiar caminho':'Copiar endereço',()=>copia(p.cam,'Copiado.')),pc&&b('lixo',marc.has(p.k)?'Desmarcar para remover':'Marcar para remover',()=>marca(p,!marc.has(p.k)),marc.has(p.k)?'':'x'));
  document.body.append(e);const r=dono.getBoundingClientRect();e.style.top=r.bottom+4+'px';e.style.left=Math.min(r.right-e.offsetWidth,innerWidth-e.offsetWidth-8)+'px';dono.setAttribute('aria-expanded','true');pop={e,dono};e.querySelector('button').focus();
  e.onkeydown=x=>{const l=[...e.children],i=l.indexOf(document.activeElement);if(x.key==='ArrowDown'||x.key==='ArrowUp'){x.preventDefault();l[(i+(x.key==='ArrowDown'?1:-1)+l.length)%l.length].focus()}else if(x.key==='Escape'){x.stopPropagation();some();dono.focus()}}}
addEventListener('pointerdown',e=>{if(pop&&!pop.e.contains(e.target)&&!pop.dono.contains(e.target))some()});
const janela=(...f)=>{const d=$('dlg');d.replaceChildren(...f.flat().filter(Boolean));if(!d.open)d.showModal()};
const RES=/^(con|prn|aux|nul|com\d|lpt\d)(\..*)?$/i;
function erroNome(p,n){if(!n)return'';if(/[<>:"/\\|?*]/.test(n))return'O Windows não aceita estes caracteres: < > : " / \\ | ? *';if(/[. ]$/.test(n)||RES.test(n))return'O Windows não aceita esse nome.';
  const o=PS.find(x=>x!==p&&x.onde!=='github'&&x.cat===p.cat&&(nomes[x.k]||x.pasta).toLowerCase()===n.toLowerCase());return o?`Já existe em ${p.cat}: ${o.nome}.`:''}
function renomeia(p){const i=el('input',{class:'campo','aria-label':'Nome novo da pasta',autocomplete:'off',spellcheck:'false',value:nomes[p.k]||p.sug||p.pasta}),er=el('p',{class:'erro',role:'alert'}),ok=el('button',{class:'b p',type:'submit'},'Guardar nome');
  i.oninput=()=>{const e=erroNome(p,i.value.trim());er.textContent=e;ok.disabled=!!e};
  janela(el('form',{method:'dialog',onsubmit:()=>{const n=i.value.trim();faz('nome',{k:p.k,nome:n===p.pasta?'':n})}},el('h2',{},'Nome novo da pasta'),el('p',{},`Hoje se chama “${p.pasta}”. O nome novo fica guardado em nomes.json. A pasta não é renomeada agora.`),i,er,
    el('div',{class:'acoes'},nomes[p.k]&&el('button',{class:'b x',type:'button',onclick:()=>{faz('nome',{k:p.k,nome:''});$('dlg').close()}},'Tirar nome'),el('button',{class:'b',type:'button',onclick:()=>$('dlg').close()},'Cancelar'),ok)));i.oninput();i.select()}
async function ajustes(){const c=await faz('ajustes',{});if(!c)return;
  const op=(k,r,s)=>{const b=el('button',{class:'op',role:'switch','aria-checked':String(c[k]),onclick:async()=>{const n=await faz('ajustes',{[k]:b.getAttribute('aria-checked')!=='true'});if(n)b.setAttribute('aria-checked',String(n[k]))}},el('span',{},r,el('small',{},s)),el('span',{class:'ch'},el('i')));return b};
  janela(el('h2',{},'Ajustes',el('small',{class:'ver'},'Omnia '+versao)),op('bandeja','Continuar na bandeja ao fechar','A tela é desligada e o que estiver rodando continua.'),op('windows','Abrir junto com o Windows','Começa direto na bandeja, sem janela.'),
    el('div',{class:'op'},el('span',{},'Lista de projetos',el('small',{},'Salvou o arquivo, a tela muda na hora.')),el('button',{class:'b',onclick:()=>faz('abrir',{oque:'ajuda'})},'Como editar'),el('button',{class:'b',onclick:()=>faz('abrir',{oque:'lista'})},'Abrir')),
    el('div',{class:'acoes'},el('button',{class:'b x',onclick:sair},'Sair do Omnia'),el('button',{class:'b p',autofocus:true,onclick:()=>$('dlg').close()},'Pronto')))}
function sair(){const n=Object.values(procs).filter(s=>vivo(s)&&!s.programa).length;if(!n)return faz('sair');
  janela(el('h2',{},'Sair do Omnia?'),el('p',{},n===1?'O projeto que está rodando também vai parar.':`Os ${n} projetos que estão rodando também vão parar.`),el('div',{class:'acoes'},el('button',{class:'b',onclick:()=>$('dlg').close()},'Cancelar'),el('button',{class:'b x',onclick:()=>faz('sair')},'Sair e parar')))}
for(const i of['dlg','foto'])$(i).onclick=e=>{if(e.target===$(i)||i==='foto')$(i).close()};

/* ---------- situação da leitura ---------- */
function mostraSinc(){const s=sinc,m=Math.round((Date.now()-s.em)/6e4);
  $('sinc').textContent=s.lendo?(s.total>1?`Lendo ${s.feitos} de ${s.total}`:'Lendo a pasta'):!s.em?'':m<1?'Atualizado agora':m<60?`Atualizado há ${m} min`:m<1440?`Atualizado há ${Math.round(m/60)} h`:`Atualizado em ${curta(s.em)}`;
  $('reler').disabled=!!s.lendo;$('reler').style.opacity=s.lendo?.4:'';
  const f=(t)=>el('div',{class:'faixa',role:'alert'},el('p',{},t),el('button',{class:'b',onclick:()=>faz('abrir',{oque:'lista'})},'Abrir projetos.json')),av=s.avisos||[];
  $('faixas').replaceChildren(...[s.erro&&f(`${s.erro} A tela mostra a última versão boa.`),!s.erro&&av.length>0&&f(av[0]+(av.length>1?` E mais ${plural(av.length-1,'aviso','avisos')}.`:''))].filter(Boolean))}

/* ---------- ligação com o app ---------- */
const indexa=()=>{idx=new Map(PS.map(p=>[p.k,norm([p.nome,p.tipo,p.d,p.cam,p.cat,p.tec.join(' '),nomes[p.k]||''].join(' '))]))};
let pend=0;const logo=()=>{if(!pend)pend=requestAnimationFrame(()=>{pend=0;desenha()})};
const junta=d=>{const v=JSON.stringify(acha1(atual));PS=d;medido=null;indexa();logo();if(atual&&JSON.stringify(acha1(atual))!==v)mostra()};
const liga=[ouve('projetos',junta),ouve('raiz',r=>{poeRaiz(r);logo()}),
 ouve('projeto',p=>{const i=PS.findIndex(x=>x.k===p.k);if(i<0||JSON.stringify(PS[i])===JSON.stringify(p))return;PS[i]=p;medido=null;indexa();logo();if(p.k===atual)mostra()}),
 ouve('detalhe',async k=>{if(k===atual){const d=await pede('detalhe',{k,conferir:false}).catch(()=>null);if(k===atual){detalhe=d;abas()}}}),
 ouve('sinc',s=>{const acabou=sinc.lendo&&!s.lendo;sinc=s;mostraSinc();if(acabou&&vista==='espaco')leDiscos()}),
 ouve('proc',p=>{procs[p.id]={log:'',...procs[p.id],...p};logo();if(p.k===atual){acoes();terminais()}}),
 ouve('zera',id=>{if(procs[id])procs[id].log=''}),
 ouve('log',([id,t])=>{const s=procs[id];if(!s)return;s.log=(s.log+t).slice(-200000);const pre=document.querySelector(`.term[data-id="${CSS.escape(id)}"] pre`);
   if(pre){const f=pre.scrollHeight-pre.scrollTop-pre.clientHeight<40;if(pre.textContent.length>300000)pre.textContent=s.log;else pre.append(t);if(f)pre.scrollTop=1e9}}),
 ouve('nomes',n=>{nomes=n;indexa();logo();acoes()}),
 ouve('marcados',m=>{marc=new Set(m);logo();acoes()})];
$('q').before(ic('busca'));for(const[b,i]of[['reler','reler'],['cfg','cfg'],['mini','mini'],['maxi','maxi'],['fecha','x']])$(b).append(ic(i));
$('mini').onclick=()=>jan.minimize();$('maxi').onclick=()=>jan.toggleMaximize();$('fecha').onclick=()=>jan.close();
$('cfg').onclick=ajustes;$('reler').onclick=()=>faz('atualizar');
$('q').oninput=()=>{lateral();lista();$('lista').scrollTop=0};
$('q').onkeydown=e=>{if((e.key==='ArrowDown'||e.key==='Enter')&&vistos.length){e.preventDefault();abre(vistos[0],true)}};
$('lista').onkeydown=e=>{const l=e.target.closest('.lin');if(!l||e.target!==l)return;const i=vistos.indexOf(l.dataset.k),n={ArrowDown:i+1,ArrowUp:i-1,Home:0,End:vistos.length-1}[e.key];
  if(n!==undefined){e.preventDefault();if(n<0)$('q').focus();else if(vistos[n])atual?abre(vistos[n],true):focaLin(vistos[n])}else if(e.key==='Enter'||e.key===' '){e.preventDefault();abre(l.dataset.k,true)}};
addEventListener('keydown',e=>{if((e.ctrlKey&&(e.key==='k'||e.key==='f'))||(e.key==='/'&&!/INPUT/.test(e.target.tagName))){e.preventDefault();if(!document.querySelector('dialog[open]')){$('q').focus();$('q').select()}}
  else if(e.key==='Escape'&&!document.querySelector('dialog[open]')){if(pop)some();else if(document.activeElement===$('q')&&$('q').value){$('q').value='';desenha()}else if(atual)fecha()}
  else if(e.key==='F5'||(e.ctrlKey&&e.key==='r')){e.preventDefault();faz('atualizar')}});
addEventListener('contextmenu',e=>{const l=e.target.closest('.lin');if(!e.target.closest('input,pre,dd,.desc'))e.preventDefault();if(l){abre(l.dataset.k)}});
addEventListener('focus',()=>{if(atual)pede('detalhe',{k:atual,conferir:true}).catch(()=>{})});
setInterval(mostraSinc,30000);
Promise.all(liga).then(async()=>{const e=await pede('estado');PS=e.projetos;procs=Object.fromEntries(e.procs.map(p=>[p.id,p]));nomes=e.nomes;versao=e.versao;poeRaiz(e.raiz);marc=new Set(e.marcados);sinc=e.sinc;
  if(!cats().includes(vista.slice(2))&&acha(vista)[0]!==vista)vista='todos';medido=null;indexa();desenha();mostraSinc();if(vista==='espaco')leDiscos();document.documentElement.dataset.pronto='1'}).catch(e=>avisa('Não consegui abrir a lista: '+e));
