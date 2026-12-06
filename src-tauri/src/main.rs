#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use librqbit::{Api, AddTorrent, Session, api::{ApiTorrentListOpts, TorrentIdOrHash}};
use tauri::{Manager, State};
use serde_json::Value;

fn err(e: impl std::fmt::Display) -> String { e.to_string() }

#[tauri::command]
fn list_torrents(api: State<'_, Api>) -> Result<Value,String> {
    serde_json::to_value(api.api_torrent_list_ext(ApiTorrentListOpts {with_stats:true})).map_err(err)
}
#[tauri::command]
async fn add_magnet(api: State<'_, Api>, link: String) -> Result<(),String> {
    if !link.starts_with("magnet:?") {return Err("Expected magnet link".into());}
    api.api_add_torrent(AddTorrent::from_url(&link),None).await.map_err(err)?;
    Ok(())
}
#[tauri::command]
async fn add_file(api: State<'_, Api>, path: String) -> Result<(),String> {
    let path=std::path::PathBuf::from(path);
    if path.extension().and_then(|s|s.to_str())!=Some("torrent"){return Err("Expected .torrent file".into());}
    let bytes=tokio::fs::read(path).await.map_err(err)?;
    api.api_add_torrent(AddTorrent::from_bytes(bytes),None).await.map_err(err)?;
    Ok(())
}
#[tauri::command]
async fn torrent_action(api: State<'_, Api>, id:String, action:String)->Result<(),String>{
    let id=TorrentIdOrHash::parse(&id).map_err(err)?;
    match action.as_str(){
        "pause"=>api.api_torrent_action_pause(id).await,
        "start"=>api.api_torrent_action_start(id).await,
        "forget"=>api.api_torrent_action_forget(id).await,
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
            let session=tauri::async_runtime::block_on(Session::new(path))?;
            app.manage(Api::new(session,None));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![list_torrents,add_magnet,add_file,torrent_action])
        .build(tauri::generate_context!())
        .expect("failed to initialize DarkTorrent")
        .run(|app,event|{if let tauri::RunEvent::Exit=event{let api=app.state::<Api>();tauri::async_runtime::block_on(api.session().stop());}});
}
