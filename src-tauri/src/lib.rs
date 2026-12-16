mod domain;
use chrono::{Datelike, Local, NaiveDate, TimeZone, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{collections::BTreeMap, sync::Mutex};
use tauri::{Manager, State};
use uuid::Uuid;

struct Db(Mutex<Connection>);
#[derive(Serialize)] struct Task { id: String, title: String, archived: bool }
#[derive(Serialize)] struct AppState { tasks: Vec<Task>, active_task_id: Option<String>, active_started_at: Option<String> }
#[derive(Serialize)] struct Row { task_id: String, title: String, duration_ms: i64 }
#[derive(Serialize)] struct DayBill { date: String, rows: Vec<Row>, total_ms: i64, target_minutes: i64 }
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn init(db: &Connection) -> rusqlite::Result<()> {
 db.execute_batch("PRAGMA foreign_keys=ON;
 CREATE TABLE IF NOT EXISTS tasks(id TEXT PRIMARY KEY,title TEXT NOT NULL COLLATE NOCASE UNIQUE,archived INTEGER NOT NULL DEFAULT 0);
 CREATE TABLE IF NOT EXISTS intervals(id TEXT PRIMARY KEY,task_id TEXT NOT NULL REFERENCES tasks(id),start_ms INTEGER NOT NULL,end_ms INTEGER, CHECK(end_ms IS NULL OR end_ms>=start_ms));
 CREATE UNIQUE INDEX IF NOT EXISTS only_one_open_interval ON intervals((1)) WHERE end_ms IS NULL;
 CREATE TABLE IF NOT EXISTS schedule(weekday INTEGER PRIMARY KEY CHECK(weekday BETWEEN 1 AND 7), minutes INTEGER NOT NULL CHECK(minutes BETWEEN 0 AND 1440));")?;
 for day in 1..=7 { db.execute("INSERT OR IGNORE INTO schedule(weekday,minutes) VALUES(?1,?2)",params![day,if day<=5 {480} else {0}])?; }
 Ok(())
}
fn active(db: &Connection) -> rusqlite::Result<Option<(String,i64)>> {
 db.query_row("SELECT task_id,start_ms FROM intervals WHERE end_ms IS NULL",[],|r|Ok((r.get(0)?,r.get(1)?))).optional()
}
#[tauri::command] fn get_state(db: State<'_,Db>) -> Result<AppState,String> {
 let conn=db.0.lock().map_err(err)?;
 let mut q=conn.prepare("SELECT id,title,archived FROM tasks ORDER BY title").map_err(err)?;
 let tasks=q.query_map([],|r|Ok(Task{id:r.get(0)?,title:r.get(1)?,archived:r.get::<_,i64>(2)?!=0})).map_err(err)?.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
 let current=active(&conn).map_err(err)?;
 Ok(AppState {tasks,active_task_id:current.as_ref().map(|x|x.0.clone()),active_started_at:current.and_then(|x|chrono::DateTime::from_timestamp_millis(x.1).map(|t|t.to_rfc3339()))})
}
#[tauri::command] fn create_task(title: String,db: State<'_,Db>) -> Result<Task,String> {
 let title=title.trim(); if title.is_empty() || title.chars().count()>160 {return Err("Task title must contain 1 to 160 characters".into())}
 let id=Uuid::new_v4().to_string();
 db.0.lock().map_err(err)?.execute("INSERT INTO tasks(id,title) VALUES(?1,?2)",params![id,title]).map_err(err)?;
 Ok(Task{id,title:title.into(),archived:false})
}
#[tauri::command] fn start_task(task_id: String,db: State<'_,Db>) -> Result<(),String> {
 let mut conn=db.0.lock().map_err(err)?;
 let tx=conn.transaction().map_err(err)?;
 let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM tasks WHERE id=?1 AND archived=0)",[&task_id],|r|r.get(0)).map_err(err)?;
 if !exists {return Err("Task does not exist or is archived".into())}
 if active(&tx).map_err(err)?.is_some_and(|a|a.0==task_id) {return Ok(())}
 let now=Utc::now().timestamp_millis();
 tx.execute("UPDATE intervals SET end_ms=?1 WHERE end_ms IS NULL",[now]).map_err(err)?;
 tx.execute("INSERT INTO intervals(id,task_id,start_ms) VALUES(?1,?2,?3)",params![Uuid::new_v4().to_string(),task_id,now]).map_err(err)?;
 tx.commit().map_err(err)
}
#[tauri::command] fn pause_task(db: State<'_,Db>) -> Result<(),String> {
 db.0.lock().map_err(err)?.execute("UPDATE intervals SET end_ms=?1 WHERE end_ms IS NULL",[Utc::now().timestamp_millis()]).map_err(err)?;Ok(())
}
fn day_bill(conn:&Connection,date:&str) -> Result<DayBill,String> {
 let day=NaiveDate::parse_from_str(date,"%Y-%m-%d").map_err(err)?;
 let start=day.and_hms_opt(0,0,0).ok_or("Invalid day")?.and_local_timezone(Local).earliest().ok_or("Ambiguous local midnight")?.timestamp_millis();
 let next=day.succ_opt().ok_or("Invalid next day")?;
 let end=next.and_hms_opt(0,0,0).ok_or("Invalid next day")?.and_local_timezone(Local).earliest().ok_or("Ambiguous local midnight")?.timestamp_millis();
 let mut q=conn.prepare("SELECT i.task_id,t.title,i.start_ms,COALESCE(i.end_ms,?3) FROM intervals i JOIN tasks t ON t.id=i.task_id WHERE i.start_ms<?2 AND COALESCE(i.end_ms,?3)>?1").map_err(err)?;
 let now=Utc::now().timestamp_millis();
 let entries=q.query_map(params![start,end,now],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,i64>(3)?))).map_err(err)?;
 let mut groups:BTreeMap<String,(String,i64)>=BTreeMap::new();
 for entry in entries {let (id,title,a,b)=entry.map_err(err)?; let delta=domain::overlap_ms(a,b,start,end);let x=groups.entry(id).or_insert((title,0));x.1+=delta;}
 let rows:Vec<Row>=groups.into_iter().map(|(task_id,(title,duration_ms))|Row{task_id,title,duration_ms}).collect();
 let total_ms=rows.iter().map(|r|r.duration_ms).sum();
 let weekday=day.weekday().number_from_monday();
 let target_minutes=conn.query_row("SELECT minutes FROM schedule WHERE weekday=?1",[weekday],|r|r.get(0)).map_err(err)?;
 Ok(DayBill{date:date.into(),rows,total_ms,target_minutes})
}
#[tauri::command]
fn get_day_bill(
    date: String,
    db: State<'_, Db>,
) -> Result<DayBill, String> {
    let conn = db.0.lock().map_err(err)?;
    day_bill(&conn, &date)
}
#[tauri::command]
fn get_schedule(
    db: State<'_, Db>,
) -> Result<Vec<i64>, String> {
    let conn = db.0.lock().map_err(err)?;

    let mut stmt = conn
        .prepare("SELECT minutes FROM schedule ORDER BY weekday")
        .map_err(err)?;

    let minutes = stmt
        .query_map([], |row| row.get(0))
        .map_err(err)?
        .collect::<rusqlite::Result<Vec<i64>>>()
        .map_err(err)?;

    Ok(minutes)
}
#[tauri::command] fn set_schedule(minutes:Vec<i64>,db:State<'_,Db>)->Result<(),String>{
 if minutes.len()!=7 || minutes.iter().any(|&n|!(0..=1440).contains(&n)){return Err("Expected seven values between 0 and 1440".into())}
 let mut conn=db.0.lock().map_err(err)?;let tx=conn.transaction().map_err(err)?;
 for (i,m) in minutes.iter().enumerate(){tx.execute("UPDATE schedule SET minutes=?1 WHERE weekday=?2",params![m,i+1]).map_err(err)?;}tx.commit().map_err(err)
}
fn csv_cell(s:&str)->String{let safe=if s.chars().next().is_some_and(|c| matches!(c, '='|'+'|'-'|'@'|'\t'|'\r')) {format!("'{s}")}else{s.into()};format!("\"{}\"",safe.replace('"',"\"\""))}
#[tauri::command] fn export_day_csv(date:String,db:State<'_,Db>)->Result<String,String>{
 let conn = db.0.lock().map_err(err)?;
 let bill = day_bill(&conn, &date)?;
 let mut csv=String::from("date,task_id,task_title,duration_ms\r\n");
 for r in bill.rows {csv.push_str(&format!("{},{},{},{}\r\n",csv_cell(&date),csv_cell(&r.task_id),csv_cell(&r.title),r.duration_ms));}Ok(csv)
}
#[tauri::command] fn show_main(app:tauri::AppHandle)->Result<(),String>{let w=app.get_webview_window("main").ok_or("Main window missing")?;w.show().map_err(err)?;w.set_focus().map_err(err)}
#[tauri::command] fn show_floating(app:tauri::AppHandle)->Result<(),String>{let w=app.get_webview_window("floating").ok_or("Floating window missing")?;w.show().map_err(err)?;w.set_focus().map_err(err)}

#[cfg(test)] mod tests {
 use super::*;
 #[test] fn single_active_interval_constraint(){let mut c=Connection::open_in_memory().unwrap();init(&c).unwrap();c.execute("INSERT INTO tasks(id,title) VALUES('a','A'),('b','B')",[]).unwrap();let tx=c.transaction().unwrap();tx.execute("INSERT INTO intervals(id,task_id,start_ms) VALUES('x','a',1)",[]).unwrap();assert!(tx.execute("INSERT INTO intervals(id,task_id,start_ms) VALUES('y','b',2)",[]).is_err());}
 #[test] fn day_aggregation_of_repeated_task(){let c=Connection::open_in_memory().unwrap();init(&c).unwrap();c.execute("INSERT INTO tasks(id,title) VALUES('a','A')",[]).unwrap();let day=Local::now().date_naive();let start=day.and_hms_opt(9,0,0).unwrap().and_local_timezone(Local).earliest().unwrap().timestamp_millis();for (i,a,b) in [("1",0,30),("2",60,105)] {c.execute("INSERT INTO intervals(id,task_id,start_ms,end_ms) VALUES(?1,'a',?2,?3)",params![i,start+a*60000,start+b*60000]).unwrap();}let bill=day_bill(&c,&day.to_string()).unwrap();assert_eq!(bill.rows.len(),1);assert_eq!(bill.total_ms,75*60000);}
 #[test] fn csv_formula_injection_escaped(){assert_eq!(csv_cell("=SUM(1)"),"\"'=SUM(1)\"");}
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run(){
 use tauri::menu::{Menu,MenuItem};
 use tauri::tray::TrayIconBuilder;
 tauri::Builder::default()
  .setup(|app|{
   let path=app.path().app_data_dir()?;std::fs::create_dir_all(&path)?;
   let conn=Connection::open(path.join("timeledger.sqlite"))?;init(&conn)?;app.manage(Db(Mutex::new(conn)));
   let show=MenuItem::with_id(app,"show","Open TimeLedger",true,None::<&str>)?;
   let timer=MenuItem::with_id(app,"timer","Floating timer",true,None::<&str>)?;
   let quit=MenuItem::with_id(app,"quit","Quit",true,None::<&str>)?;
   let menu=Menu::with_items(app,&[&show,&timer,&quit])?;
   TrayIconBuilder::new().icon(app.default_window_icon().cloned().unwrap_or_else(|| tauri::image::Image::new_owned(vec![39,115,201,255],1,1))).menu(&menu).on_menu_event(|app,event|{
    match event.id().as_ref(){"show"=>{if let Some(w)=app.get_webview_window("main"){let _=w.show();let _=w.set_focus();}},"timer"=>{if let Some(w)=app.get_webview_window("floating"){let _=w.show();let _=w.set_focus();}},"quit"=>{if let Some(db)=app.try_state::<Db>(){let _=pause_task(db);}app.exit(0);},_=>{}}
   }).build(app)?;
   for name in ["main","floating"]{if let Some(w)=app.get_webview_window(name){let to_hide=w.clone();w.on_window_event(move |event|{if let tauri::WindowEvent::CloseRequested{api,..}=event{api.prevent_close();let _=to_hide.hide();}});}}
   Ok(())
  })
  .invoke_handler(tauri::generate_handler![get_state,create_task,start_task,pause_task,get_day_bill,get_schedule,set_schedule,export_day_csv,show_main,show_floating])
  .run(tauri::generate_context!()).expect("TimeLedger failed to start");
}
