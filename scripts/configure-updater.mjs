import fs from "node:fs";
const pubkey=process.env.TAURI_SIGNING_PUBLIC_KEY;
if(!pubkey?.trim()||!process.env.TAURI_SIGNING_PRIVATE_KEY?.trim())throw new Error("Missing OTA signing keys");
const path="src-tauri/tauri.conf.json";
const config=JSON.parse(fs.readFileSync(path,"utf8"));
config.bundle.createUpdaterArtifacts=true;
config.plugins={...config.plugins,updater:{pubkey:pubkey.trim(),endpoints:["https://github.com/iamdarkls/DarkTorrent/releases/latest/download/latest.json"]}};
fs.writeFileSync(path,JSON.stringify(config,null,2)+"\n");
