#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use librqbit::{Api, AddTorrent, AddTorrentOptions, Session, SessionOptions, SessionPersistenceConfig, api::{ApiTorrentListOpts, TorrentIdOrHash}};
use tauri::{Manager, State};
use serde_json::Value;
use std::{collections::HashSet, num::NonZeroU32, path::PathBuf, sync::Mutex};
use serde::{Serialize, Deserialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
struct Settings { folder: String, download_kib: u32, upload_kib: u32 }
struct SettingsState { path: PathBuf, value: Mutex<Settings> }
fn rate(kib:u32)->Option<NonZeroU32>{NonZeroU32::new(kib.saturating_mul(1024))}
fn options(settings: &SettingsState)->Result<AddTorrentOptions,String>{
    let folder=settings.value.lock().map_err(err)?.folder.clone();
    Ok(AddTorrentOptions{output_folder:Some(folder),..Default::default()})
}
#[tauri::command]
fn get_settings(settings:State<'_,SettingsState>)->Result<Settings,String>{Ok(settings.value.lock().map_err(err)?.clone())}
#[tauri::command]
fn save_settings(api:State<'_,Api>, settings:State<'_,SettingsState>, value:Settings)->Result<(),String>{
    let folder=PathBuf::from(&value.folder);
    if !folder.is_absolute(){return Err("Choose an absolute download directory".into());}
    std::fs::create_dir_all(&folder).map_err(err)?;
    if value.download_kib>4_194_303 || value.upload_kib>4_194_303{return Err("Rate limit too large".into());}
    let mut current=settings.value.lock().map_err(err)?;
    let temp=settings.path.with_extension("tmp");
    std::fs::write(&temp,serde_json::to_vec_pretty(&value).map_err(err)?).map_err(err)?;
    std::fs::rename(temp,&settings.path).map_err(err)?;
    api.session().ratelimits.set_download_bps(rate(value.download_kib));
    api.session().ratelimits.set_upload_bps(rate(value.upload_kib));
    *current=value;
    Ok(())
}
#[tauri::command]
fn torrent_details(api:State<'_,Api>,id:String)->Result<Value,String>{
    let id=TorrentIdOrHash::parse(&id).map_err(err)?;
    serde_json::to_value(api.api_torrent_details(id).map_err(err)?).map_err(err)
}
#[tauri::command]
async fn select_files(api:State<'_,Api>,id:String,files:Vec<usize>)->Result<(),String>{
    if files.is_empty(){return Err("Select at least one file".into());}
    let id=TorrentIdOrHash::parse(&id).map_err(err)?;
    api.api_torrent_action_update_only_files(id,&files.into_iter().collect::<HashSet<_>>()).await.map_err(err)?;
    Ok(())
}

fn err(e: impl std::fmt::Display) -> String { e.to_string() }

#[tauri::command]
fn list_torrents(api: State<'_, Api>) -> Result<Value,String> {
    serde_json::to_value(api.api_torrent_list_ext(ApiTorrentListOpts {with_stats:true})).map_err(err)
}
#[tauri::command]
async fn add_magnet(api: State<'_, Api>, link: String, settings: State<'_,SettingsState>) -> Result<(),String> {
    if !link.starts_with("magnet:?") {return Err("Expected magnet link".into());}
    api.api_add_torrent(AddTorrent::from_url(&link),Some(options(&settings)?)).await.map_err(err)?;
    Ok(())
}
#[tauri::command]
async fn add_file(api: State<'_, Api>, path: String, settings: State<'_,SettingsState>) -> Result<(),String> {
    let path=std::path::PathBuf::from(path);
    if path.extension().and_then(|s|s.to_str())!=Some("torrent"){return Err("Expected .torrent file".into());}
    let bytes=tokio::fs::read(path).await.map_err(err)?;
    api.api_add_torrent(AddTorrent::from_bytes(bytes),Some(options(&settings)?)).await.map_err(err)?;
    Ok(())
}
#[tauri::command]
async fn torrent_action(api: State<'_, Api>, id:String, action:String)->Result<(),String>{
    let id=TorrentIdOrHash::parse(&id).map_err(err)?;
    match action.as_str(){
        "pause"=>api.api_torrent_action_pause(id).await,
        "start"=>api.api_torrent_action_start(id).await,
        "forget"=>api.api_torrent_action_forget(id).await,
        "delete"=>api.api_torrent_action_delete(id).await,
        _=>return Err("Unknown action".into())
    }.map_err(err)?;
    Ok(())
}
fn main(){
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app|{
            let path=app.path().download_dir()?.join("DarkTorrent");
            std::fs::create_dir_all(&path)?;
            let data=app.path().app_data_dir()?;
            std::fs::create_dir_all(&data)?;
            let settings_path=data.join("settings.json");
            let value:Settings=match std::fs::read(&settings_path){
                Ok(bytes)=>serde_json::from_slice(&bytes)?,
                Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Settings{folder:path.to_string_lossy().into_owned(),download_kib:0,upload_kib:0},
                Err(e)=>return Err(e.into()),
            };
            let session=tauri::async_runtime::block_on(Session::new_with_opts(path,SessionOptions{persistence:Some(SessionPersistenceConfig::Json{folder:Some(data.join("session"))}),fastresume:true,..Default::default()}))?;
            session.ratelimits.set_download_bps(rate(value.download_kib));
            session.ratelimits.set_upload_bps(rate(value.upload_kib));
            app.manage(SettingsState{path:settings_path,value:Mutex::new(value)});
            app.manage(Api::new(session,None));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![list_torrents,add_magnet,add_file,torrent_action,get_settings,save_settings,torrent_details,select_files])
        .build(tauri::generate_context!())
        .expect("failed to initialize DarkTorrent")
        .run(|app,event|{if let tauri::RunEvent::Exit=event{let api=app.state::<Api>();tauri::async_runtime::block_on(api.session().stop());}});
}
