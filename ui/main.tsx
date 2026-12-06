import React, {useEffect,useState} from "react";
import {createRoot} from "react-dom/client";
import {invoke} from "@tauri-apps/api/core";
import {open} from "@tauri-apps/plugin-dialog";
import {check} from "@tauri-apps/plugin-updater";
import {relaunch} from "@tauri-apps/plugin-process";
import "./style.css";
type Stats={progress_bytes?:number,total_bytes?:number,state?:string,finished?:boolean,live?:{download_speed?:{mbps?:number},upload_speed?:{mbps?:number}}};
type Torrent={id:number,name?:string,info_hash:string,stats?:Stats};
function App(){
 const [items,setItems]=useState<Torrent[]>([]),[magnet,setMagnet]=useState(""),[error,setError]=useState(""),[status,setStatus]=useState(""),[busy,setBusy]=useState(false),[filter,setFilter]=useState("all");
 const refresh=async()=>{const r=await invoke<{torrents:Torrent[]}>("list_torrents");setItems(r.torrents)};
 useEffect(()=>{let active=true;let timer:ReturnType<typeof setTimeout>;const poll=async()=>{try{const r=await invoke<{torrents:Torrent[]}>("list_torrents");if(active)setItems(r.torrents)}catch(e){if(active)setError(String(e))}finally{if(active)timer=setTimeout(poll,1000)}};void poll();return()=>{active=false;clearTimeout(timer)}},[]);
 const run=async(fn:()=>Promise<void>)=>{setBusy(true);setError("");try{await fn();await refresh()}catch(e){setError(String(e))}finally{setBusy(false)}};
 const add=()=>run(async()=>{if(!magnet.trim().startsWith("magnet:?"))throw Error("Введите magnet-ссылку");await invoke("add_magnet",{link:magnet.trim()});setMagnet("")});
 const file=()=>run(async()=>{const p=await open({multiple:false,filters:[{name:"Torrent",extensions:["torrent"]}]});if(typeof p==="string")await invoke("add_file",{path:p})});
 const update=()=>run(async()=>{setStatus("Проверяем обновления…");try{const u=await check();if(!u){setStatus("Установлена последняя версия");return}if(!window.confirm("Установить обновление "+u.version+"?")){setStatus("Обновление отложено");return}setStatus("Загрузка подписанного обновления…");await u.downloadAndInstall();await relaunch()}catch(e){setStatus("Обновление недоступно");throw e}});
 const visible=items.filter(t=>filter==="all"||(filter==="done"?t.stats?.finished:!t.stats?.finished));
 return <div className="layout"><aside><h2>◈ DarkTorrent</h2><small>BITTORRENT CLIENT</small>{[["all","Все торренты"],["active","Загрузки"],["done","Завершённые"]].map(([key,title])=><button key={key} className={filter===key?"selected":""} onClick={()=>setFilter(key)}>{title}</button>)}<div className="bottom"><button disabled={busy} onClick={update}>Проверить обновления</button><small>v0.1.0</small></div></aside><main><h1>Торренты <span>{items.length}</span></h1><div className="toolbar"><input value={magnet} onChange={e=>setMagnet(e.target.value)} placeholder="magnet:?xt=…" aria-label="Magnet link"/><button disabled={busy} onClick={add}>Добавить magnet</button><button disabled={busy} onClick={file}>+ .torrent</button></div>{error&&<p role="alert" className="error">{error}</p>}{status&&<p role="status">{status}</p>}{!visible.length&&<div className="empty">Нет торрентов. Добавьте magnet-ссылку или файл.</div>}{visible.map(t=>{const s=t.stats;const progress=s?.total_bytes?Math.min(100,100*(s.progress_bytes??0)/s.total_bytes):0;return <article key={t.id}><div className="head"><strong>{t.name||t.info_hash}</strong><span>{s?.finished?"Готово":s?.state??"Подготовка"}</span></div><progress max={100} value={progress}/><div className="head"><small>{progress.toFixed(1)}% · ↓ {s?.live?.download_speed?.mbps?.toFixed(2)??"0"} MB/s · ↑ {s?.live?.upload_speed?.mbps?.toFixed(2)??"0"} MB/s</small><div className="actions">{[["pause","Пауза"],["start","Старт"],["forget","Убрать"]].map(([action,label])=><button key={action} disabled={busy} onClick={()=>run(async()=>{await invoke("torrent_action",{id:String(t.id),action})})}>{label}</button>)}</div></div></article>})}</main></div>
}
createRoot(document.getElementById("root")!).render(<App/>);
