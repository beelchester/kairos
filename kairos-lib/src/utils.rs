pub fn format_duration(duration: i32) -> String {
    let minutes = duration / 60;
    let hours = minutes / 60;
    let rem_minutes = minutes % 60;
    let seconds = duration % 60;
    if hours > 0 {
        format!("{hours}:{rem_minutes:02}:{seconds:02}")
    } else {
        format!("{rem_minutes:02}:{seconds:02}")
    }
}
pub async fn format_stats(app: &AppState, sessions: Vec<Session>) -> Vec<(String, i32)> {
    let mut output: Vec<(String, i32)> = Vec::new();
    let mut categories: HashMap<Uuid, i32> = HashMap::new();
    for session in sessions {
        let duration = session.duration;
        let project_id = session.project_id;
        *categories.entry(project_id).or_insert(0) += duration;
    }
    let projects = app.get_projects().await;
    for (project_id, duration) in categories {
        let project = projects
            .iter()
            .find(|project| project.project_id == project_id)
            .unwrap_or_else(|| {
                eprintln!("Project not found");
                std::process::exit(1);
            });
        let project_name = project.project_name.clone();
        output.push((project_name, duration));
    }
    output
}
