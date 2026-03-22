use std::collections::HashMap;
use hyper_rustls::HttpsConnectorBuilder;
use std::error::Error;
use itertools::Itertools;
use chrono::{DateTime, Local, Utc};
use google_calendar3::{CalendarHub, api::{Event, EventDateTime}, hyper_util::{client::{legacy::Client}, rt::TokioExecutor}};
use yup_oauth2::{InstalledFlowAuthenticator, InstalledFlowReturnMethod};

pub async fn parse(content: &HashMap<String, i64>, start: DateTime<Local>, end: DateTime<Local>) -> Result<(), Box<dyn Error>>{
    
    let secret = yup_oauth2::read_application_secret("keys.json").await?;

    let https = HttpsConnectorBuilder::new()
        .with_native_roots()?
        .https_only()
        .enable_http1()
        .enable_http2()
        .build();

    let executor = TokioExecutor::new();
    let client = Client::builder(executor).build(https);
    let auth = InstalledFlowAuthenticator::builder(
        secret, 
        InstalledFlowReturnMethod::HTTPRedirect
    )
    .persist_tokens_to_disk("token.json")
    .build()
    .await?;

    let hub = CalendarHub::new(client, auth);

    let event_title = "Computer".to_string();
    let event_desc = content.clone()
        .iter()
        .map(|(k, v)| {
            let total_sec = v / 1000; // 1000 ms = 1 sec
            let hours = total_sec / 3600; // 3600 secs per hour
            let min = (total_sec % 3600) / 60; // 60 secs per min and resets to 0 at hour
            let sec = total_sec % 60; // resets to 0 at minute

            match (hours, min){
                (0, 0) => {format!("{}: {}", k, sec)},
                (0, _) => {format!("{}: {}:{:02}", k, min, sec)},
                _ => {format!("{}: {}:{:02}:{:02}", k, hours, min, sec)}
            }
        })
        .join(", ");

    let new_event = Event {

        summary: Some(event_title),
        
        description: Some(event_desc),

        start: Some(EventDateTime { 
            date_time: Some(start.with_timezone(&Utc)), 
            time_zone: None,
            ..Default::default()
         }),
         end: Some(EventDateTime { 
            date_time: Some(end.with_timezone(&Utc)), 
            time_zone: None,
            ..Default::default()
         }),
         ..Default::default()
    };
    

    let (_resp, event) = 
    hub.events()
        .insert(new_event, "primary")
        .doit()
        .await?;
    println!("Created: {:#?}", event.id);

    Ok(())

}