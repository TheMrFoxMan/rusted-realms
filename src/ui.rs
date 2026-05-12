use colored::Colorize;

pub fn health_bar(current: i32, max: i32) -> String {
    let pct = (current as f32 / max as f32).clamp(0.0, 1.0);
    let filled = (pct * 10.0).round() as usize;
    let bar: String = (0..10).map(|i| if i < filled { '█' } else { '░' }).collect();
    if pct > 0.5       { format!("[{}]", bar).green().to_string() }
    else if pct > 0.25 { format!("[{}]", bar).yellow().to_string() }
    else               { format!("[{}]", bar).red().to_string() }
}
