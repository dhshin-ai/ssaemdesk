// 쌤데스크 서비스워커 v3: 오프라인에서도 기본 화면이 뜨게
const C='ssaem-v3';
const CORE=['./','index.html','manifest.json','icon-192.png','icon-512.png','icon-maskable-512.png'];
const FONT='https://cdn.jsdelivr.net/npm/galmuri@2.40.3/dist/galmuri.css';
self.addEventListener('install',e=>{e.waitUntil(caches.open(C).then(async c=>{await c.addAll(CORE);try{await c.add(new Request(FONT,{mode:'cors'}))}catch(x){}}));self.skipWaiting()});
self.addEventListener('activate',e=>{e.waitUntil(caches.keys().then(k=>Promise.all(k.filter(x=>x!==C).map(x=>caches.delete(x)))).then(()=>self.clients.claim()))});
self.addEventListener('fetch',e=>{
  const r=e.request;if(r.method!=='GET')return;
  const u=new URL(r.url);
  // 페이지 열기: 인터넷 먼저, 안 되면 저장해 둔 화면
  if(r.mode==='navigate'){e.respondWith(fetch(r).then(res=>{const cp=res.clone();caches.open(C).then(c=>c.put('index.html',cp));return res}).catch(()=>caches.match('index.html')));return}
  // 같은 주소의 파일: 저장본을 바로 쓰고 뒤에서 새로 받기
  if(u.origin===location.origin){e.respondWith(caches.match(r,{ignoreSearch:true}).then(hit=>{const net=fetch(r).then(res=>{if(res.ok){const cp=res.clone();caches.open(C).then(c=>c.put(r,cp))}return res}).catch(()=>hit);return hit||net}));return}
  // 픽셀 폰트: 한 번 받으면 계속 저장본 사용
  if(u.hostname==='cdn.jsdelivr.net'&&u.pathname.includes('/galmuri')){e.respondWith(caches.match(r).then(hit=>hit||fetch(r).then(res=>{if(res.ok||res.type==='opaque'){const cp=res.clone();caches.open(C).then(c=>c.put(r,cp))}return res})));return}
  // 통계(GoatCounter) 등 나머지는 건드리지 않음
});
