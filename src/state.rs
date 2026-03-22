use chrono::NaiveDate;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::calendar_upload;

#[derive(Serialize, Deserialize, Default, Debug)]
struct State {
    session: Session,
    prevwindow: PrevWindow,
}

type WindowName = String;
type WindowMillis = i64;
type Content = HashMap<WindowName, WindowMillis>;

#[derive(Serialize, Deserialize, Default, Debug)]
struct Session {
    date: NaiveDate,
    amount: i32,
    instances: HashMap<i32, Instance>,
}
#[derive(Serialize, Deserialize, Default, Debug)]
struct Instance {
    start: DateTime<Local>,
    end: DateTime<Local>,
    content: Content,
}

#[derive(Serialize, Deserialize, Default, Debug)]
struct PrevWindow {
    name: WindowName,
    time: DateTime<Local>,
}

impl Session {
    fn set(&mut self, now: DateTime<Local>) {
        let now_naive = now.date_naive();
        if self.date != now_naive {
            self.date = now_naive
        }
    }
    fn update_instance(&mut self, now: DateTime<Local>) {
        self.amount += 1;
        let amount = self.amount;
        self.instances.insert(
            amount,
            Instance {
                start: now,
                end: now,
                content: HashMap::new(),
            },
        );
    }
    fn reset_instance(&mut self, now: DateTime<Local>) {
        self.amount = 0;
        let amount = self.amount;
        self.instances.clear();
        self.instances.insert(
            amount,
            Instance {
                start: now,
                end: now,
                content: HashMap::new(),
            },
        );
    }
    async fn upload_check(&mut self, now: DateTime<Local>) -> bool {
        let now_naive = now.date_naive();
        if self.date != now_naive {
            println!("Uploading");
            for instance in self.instances.values() {
                let content = &instance.content;
                calendar_upload::parse(content, instance.start, instance.end)
                    .await
                    .ok();
            }
            self.date = now_naive;
            self.reset_instance(now);
            return true;
        }
        return false;
    }
}

impl PrevWindow {
    fn set(&mut self, window: &String, time: DateTime<Local>) {
        self.name = window.to_string();
        self.time = time;
    }
}
impl State {
    fn get_diff(&self, now: DateTime<Local>) -> i64 {
        return (now.to_utc() - self.prevwindow.time.to_utc()).num_milliseconds();
    }
    fn update_wins(&mut self, window: &String, now: DateTime<Local>) {
        let mut diff = self.get_diff(now);
        if diff > 300000 {
            Session::update_instance(&mut self.session, now);
            diff = 0;
        }
        let amount = self.session.amount;
        if let Some(instance) = self.session.instances.get_mut(&amount) {
            instance.end = now;
            *instance.content.entry(window.to_string()).or_insert(0) += diff;
        }
    }
}

fn state_path() -> PathBuf {
    let home = std::env::var("HOME").expect("HOME not set");
    PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("apptracker")
        .join("state.json")
}

pub async fn set_state(win: String) {
    let right_now = Local::now();

    let path = state_path();

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let mut state: State = if path.exists() { 
        let contents = fs::read_to_string(&path).expect("failed to read state file");
        serde_json::from_str(&contents).unwrap_or_default()
    } else {
        State::default()
    };

    if Session::upload_check(&mut state.session, right_now).await {
        PrevWindow::set(&mut state.prevwindow, &win, right_now);
    }
    
    Session::set(&mut state.session, right_now);
    State::update_wins(&mut state, &win, right_now);
    PrevWindow::set(&mut state.prevwindow, &win, right_now);
    fs::write(&path, serde_json::to_string_pretty(&state).unwrap()).unwrap()
}
