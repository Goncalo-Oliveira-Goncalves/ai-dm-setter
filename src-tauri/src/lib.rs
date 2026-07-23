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
        transcription: Option<String>
    },
    Audio {
        file_path: String,
        duration_seconds: u32,
        transcription: Option<String>
    },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Response { // it's as if this stores 2 rows, prospect's response to what we said before and our response,
    pub response: Option<MessageType>, //in case it's outbound and we start from nothing, we allow this to be null
    pub scripted_response: MessageType,
    pub benchmark: Vec<MomentBenchmark>,
    pub percentage_that_pick_path: u16,
    pub keystone_that_pick_path: u32, //of all possible paths and roads, how many people are on this one?
    pub prospect_response_id: u16,
    pub our_response_id: u16,
    pub conversation_state: ConversationState,

    pub next_branching_paths: Vec<Response>, // after give our scripted response to the opener... what does the prospect do? does he wait, what does he resopnd?
    pub result: Option<String>, //if no branching path provided.
}

#[tauri::command]
fn array_build(
    method_name: &str,
    platform_name: &str,
    test_index: usize,
    variant_index: usize,
    messageToggles: &[usize]
) -> /* messages with a lot of data */ {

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
