use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Method {
    pub inbound: Inbound,
    pub outbound: Outbound,
}

// Just defining these 2 goobers

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Inbound {
    pub tests: Tests,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Outbound {
    pub tests: Tests,
}

// scripts

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Tests {
    pub tests: Vec<Test>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Test {
    pub part_we_testing: String,
    pub test_description: String,
    pub scripts: Vec<Varient>,

    pub test_results: Option<String>,
    pub number_of_people_tested_on: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Varient {
    pub varients: Vec<Script>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Script {
    pub openers: Vec<Response>, // either we open or they
    pub id: u16,                //ID of the script

    pub conversations: Vec<Conversation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MomentBenchmark {
    pub keystone: bool,
    pub benchmark_description: String,
    pub benchmark_value: u8,
    pub moment_id_connection: u16,

    pub tracked_after_test: Option<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ConversationState {
    Qualified,
    Disqualified,
    Qualifying,
    Ghosted,
    // add more over time...
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum MessageType {
    Text(String), // includes links
    Video {
        file_path: String,
        duration_seconds: u32,
        transcription: Option<String>,
    },
    Audio {
        file_path: String,
        duration_seconds: u32,
        transcription: Option<String>,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Response {
    // it's as if this stores 2 rows, prospect's response to what we said before and our response,
    pub response: Option<MessageType>, //in case it's outbound and we start from nothing, we allow this to be null
    pub scripted_response: MessageType,
    pub benchmark: Vec<MomentBenchmark>,
    pub percentage_that_pick_path: u16,
    pub keystone_that_pick_path: u32, //of all possible paths and roads, how many people are on this one?
    pub prospect_response_id: u16,
    pub our_response_id: u16,
    pub conversation_state: ConversationState,

    pub next_branching_paths: Vec<Response>, // after give our scripted response to the opener... what does the prospect do? does he wait, what does he resopnd?
    pub result: Option<String>,              //if no branching path provided.
}

// defining the conversations

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Conversations {
    pub conversations: Vec<Conversation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Conversation {
    pub messages: Vec<Message>,
    pub prospect_name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum MessageOwner {
    Prospect,
    Setter,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Message {
    pub actual_message: MessageType, //sometimes, we might have to make some minor tweaks to the script for unexpected scenarios
    pub related_message_on_script: u16, // connects to prospect_response_id or our_response_id
    pub time: u64,                   // unix timestamp
    pub from: MessageOwner,
}

// Onboarding Info

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Keys {
    pub igkey: String,

    //AIs
    pub claudekey: Option<String>, //before I thought of them thinking of what AI to choose, but I decided to allow fallback functionality (out of tokens on claude, go to other one...)
    pub codex: Option<String>,
    pub opencodezen: Option<String>,
    pub openrouter: Option<String>, // if you u deposit 10 bucks, you get 1000 DMs per day, which is more then enough, and you never have to worry about this shit again...

    //their server
    pub serverkey: Option<String>, //they can use their server forr 24/7 or not... I don't care about security, all this is stored on their device anyways....
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Questionaire {
    pub question: String,
    pub response: String, //TODO: what if they give audio?
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OnboardingInfo {
    pub keys: Keys,

    pub questionaire: Vec<Questionaire>,
    pub serverip: Option<String>,
}

// Reports & Knowledge Base

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Reports {
    // these reports are ordered automatically by which is most current
    pub creation_date: u64, //unix timestamp
    pub content: String,
    pub title: String,

    pub conversations_analyzed: Vec<Conversation>,
    pub conversations_analyzed_number: u16,

    pub tests: Vec<Test>,
}

// Settings (e.g light mode, white mode, etc..)

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum LightMode {
    Light,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Settings {
    pub onboard_info: OnboardingInfo,
    pub light_mode: LightMode,
}

// config folder function -> dirs::config_dir()
// database crate -> sqlx - 0.9.0
// https://www.youtube.com/watch?v=BWmnNipBnjo -- 17:05 ---
// DO NOT WORK ON THIS PROJECT TOMORROW (23-7-26) --- FOCUS SOLELY ON AI PROJECT --- DO NOT CHANGE THIS BEHAVIOR --- UNDER NO CIRCUNSTANCES EVEN WHEN YOU ARE WAITING FOR SOMETHING, YOU WILL GET DISTRACTED IF YOU DO.

use std::path::{Path, PathBuf};

#[tauri::command]
fn array_build(
    method_name: &str,
    platform_name: &str,
    test_index: usize,
    variant_index: usize,
    message_toggles: &[usize],
) -> Vec<Response> {
    let config_path: Option<PathBuf> = dirs::config_dir();

    let mut db_file;
    let mut db_path: Path = config_path.unwrap().clone().push("data.db");

    // check if database file exists in rust
    use std::fs;
    if fs::exists("does_not_exist.txt") {
        // if yes grab it and put it on let mut.
    } else {
        // else make it and return it
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
