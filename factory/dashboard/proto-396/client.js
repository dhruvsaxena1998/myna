// PROTOTYPE (#396): page script. JOBS is injected by build.mjs.
const $=id=>document.getElementById(id);let job;
function all(o){$('main').querySelectorAll('details').forEach(d=>d.open=o)}
function tab(k){const t=job.tabs.find(t=>t.key===k)||job.tabs[0];
 document.querySelectorAll('#tabs button').forEach(b=>b.classList.toggle('on',b.dataset.k===t.key));
 $('main').innerHTML='<div class="bar"><span>'+t.src+'</span><span><button onclick="all(true)">Expand all</button><button onclick="all(false)">Collapse all</button></span></div>'+t.html;window.afterTab&&afterTab(t.key);
 $('nav').innerHTML=t.nav.map(([id,txt,f])=>'<a class="'+(f?'f':'')+'" href="#'+id+'">'+txt+'</a>').join('');
 $('nav').querySelectorAll('a').forEach(a=>a.onclick=()=>{const d=$(a.getAttribute('href').slice(1));if(d&&d.tagName==='DETAILS')d.open=true});
 $('main').querySelectorAll('a[href$=".md"]').forEach(a=>{const f=a.getAttribute('href');const g=job.tabs.find(t=>t.src.split(', ').includes(f));if(g)a.onclick=e=>{e.preventDefault();tab(g.key)}});scrollTo(0,0)}
function load(id){job=JOBS.find(j=>j.id===id);$('title').textContent=job.title;
 $('tabs').innerHTML=job.tabs.map(t=>'<button data-k="'+t.key+'">'+t.name+(t.badge?'<span class="badge '+(/open/.test(t.badge)?'open':'')+'">'+t.badge+'</span>':'')+'</button>').join('');
 $('tabs').querySelectorAll('button').forEach(b=>b.onclick=()=>tab(b.dataset.k));tab(new URLSearchParams(location.search).get('tab')||'spec')}
// same matching as src/lib/fuzzy.ts; title hits rank above description hits
const lev=(a,b)=>{const d=Array.from({length:b.length+1},(_,j)=>j);for(let i=1;i<=a.length;i++){let p=d[0];d[0]=i;for(let j=1;j<=b.length;j++){const t=d[j];d[j]=Math.min(d[j]+1,d[j-1]+1,p+(a[i-1]===b[j-1]?0:1));p=t}}return d[b.length]};
const subseq=(t,w)=>{let i=0;for(const c of w)if(c===t[i])i++;return i===t.length};
const near=(t,w)=>t.length>=3&&(lev(t,w.slice(0,t.length))<=1||(subseq(t,w)&&w.length-t.length<=2));
const fuzzy=(q,text)=>{const hay=text.toLowerCase(),words=hay.match(/[\p{L}\p{N}:]+/gu)||[];return q.toLowerCase().split(/\s+/).filter(Boolean).every(t=>hay.includes(t)||words.some(w=>near(t,w)))};
const esc=s=>s.replace(/[&<>]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;'}[c]));
const hl=(s,q)=>{let h=esc(s);for(const t of q.toLowerCase().split(/\s+/).filter(x=>x.length>1))h=h.replace(new RegExp('('+t.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+')','ig'),'<mark>$1</mark>');return h};
let hits=[],sel=0;
function ck(){$('ck').classList.add('on');$('q').value='';find('');$('q').focus()}
function find(q){
 const own=job.index.map(e=>({...e,job:job.id})), others=JOBS.filter(j=>j!==job).map(j=>({job:j.id,k:'spec',cat:'Job',title:j.title,desc:j.id,id:''}));
 const pool=[...own,...others];
 hits=!q.trim()?own.filter(e=>e.cat==='Tab'):pool.map(e=>({e,s:e.title.toLowerCase().includes(q.trim().toLowerCase())?3:fuzzy(q,e.title)?2:fuzzy(q,e.cat+' '+e.title+' '+e.desc)?1:0})).filter(x=>x.s).sort((a,b)=>b.s-a.s).map(x=>x.e);
 hits=hits.slice(0,40);sel=0;draw(q)}
function draw(q){$('res').innerHTML=hits.map((e,i)=>'<li class="'+(i===sel?'on':'')+'" data-i="'+i+'"><span class="t">'+hl(e.title,q)+'</span><span class="c">'+esc(e.cat)+(e.job!==job.id?' · job '+e.job:'')+'</span><div class="d">'+hl(e.desc,q)+'</div></li>').join('')||'<li>No match</li>';
 $('res').querySelectorAll('li[data-i]').forEach(li=>li.onclick=()=>go(hits[+li.dataset.i]));$('res').querySelector('li.on')?.scrollIntoView({block:'nearest'})}
function go(e){$('ck').classList.remove('on');if(e.job!==job.id){$('job').value=e.job;load(e.job)}tab(e.k);if(!e.id)return;
 const el=$(e.id);if(!el)return;for(let p=el;p;p=p.parentElement)if(p.tagName==='DETAILS')p.open=true;el.scrollIntoView({block:'center'});el.classList.add('flash');setTimeout(()=>el.classList.remove('flash'),1700)}
$('q').oninput=e=>find(e.target.value);
$('q').onkeydown=e=>{if(e.key==='ArrowDown'){sel=Math.min(sel+1,hits.length-1);draw($('q').value);e.preventDefault()}else if(e.key==='ArrowUp'){sel=Math.max(sel-1,0);draw($('q').value);e.preventDefault()}else if(e.key==='Enter'&&hits[sel])go(hits[sel]);else if(e.key==='Escape')$('ck').classList.remove('on')};
$('ck').onclick=e=>{if(e.target.id==='ck')$('ck').classList.remove('on')};
addEventListener('keydown',e=>{if((e.metaKey||e.ctrlKey)&&e.key.toLowerCase()==='k'){e.preventDefault();ck()}});
$('job').innerHTML=JOBS.map(j=>'<option value="'+j.id+'">'+j.id+'</option>').join('');$('job').onchange=e=>load(e.target.value);load(JOBS[0].id);
