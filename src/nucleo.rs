
// Sailing core: start-line bias, point of sail, simple polar speed, VMG, leg times.
pub fn demo_json() -> String {
    r#"{"wind_dir":0,"wind_kn":12,"line_bearing":84,"legs":[{"name":"beat","course":45,"distance_nm":1.2},{"name":"reach","course":120,"distance_nm":0.9},{"name":"run","course":185,"distance_nm":1.4}]}"#.to_string()
}
fn all_numbers(text: &str, key: &str) -> Vec<f64> {
    let mut out = Vec::new(); let mut rest = text;
    while let Some(pos) = rest.find(key) {
        let tail = &rest[pos + key.len()..];
        let mut cur = String::new();
        for ch in tail.chars() {
            if ch.is_ascii_digit() || ch == '.' || (ch == '-' && cur.is_empty()) { cur.push(ch); }
            else if !cur.is_empty() { break; }
        }
        if let Ok(v) = cur.parse() { out.push(v); }
        rest = tail;
    }
    out
}
fn number_after(text: &str, key: &str, default: f64) -> f64 { all_numbers(text, key).first().cloned().unwrap_or(default) }
fn names(text: &str) -> Vec<String> {
    let mut out = Vec::new(); let mut rest = text;
    while let Some(pos) = rest.find("\"name\"") {
        let tail = &rest[pos + 6..];
        if let Some(s) = tail.find('"') {
            if let Some(e) = tail[s + 1..].find('"') { out.push(tail[s + 1..s + 1 + e].to_string()); }
        }
        rest = tail;
    }
    out
}
pub fn angle_diff(a: f64, b: f64) -> f64 {
    let mut d = (a - b).abs() % 360.0;
    if d > 180.0 { d = 360.0 - d; }
    d
}
pub fn point_of_sail(angle: f64) -> &'static str {
    if angle < 40.0 { "in irons" } else if angle < 55.0 { "close hauled" }
    else if angle < 80.0 { "close reach" } else if angle < 110.0 { "beam reach" }
    else if angle < 150.0 { "broad reach" } else { "run" }
}
pub fn polar_speed(angle: f64, wind_kn: f64) -> f64 {
    // Simple dinghy-ish polar: fraction of wind speed by true-wind angle.
    let frac = if angle < 40.0 { 0.0 } else if angle < 55.0 { 0.42 }
        else if angle < 80.0 { 0.52 } else if angle < 110.0 { 0.58 }
        else if angle < 150.0 { 0.55 } else { 0.45 };
    (wind_kn * frac).min(14.0)
}
#[derive(Debug)]
pub struct Leg { pub name: String, pub course: f64, pub distance: f64, pub angle: f64, pub point: &'static str, pub speed: f64, pub vmg: f64, pub minutes: f64 }
#[derive(Debug)]
pub struct Report { pub wind_dir: f64, pub wind_kn: f64, pub bias_deg: f64, pub favoured: &'static str, pub legs: Vec<Leg>, pub total_nm: f64, pub total_min: f64 }
pub fn analyze(text: &str) -> Report {
    let wind_dir = number_after(text, "\"wind_dir\"", 0.0);
    let wind_kn = number_after(text, "\"wind_kn\"", 10.0);
    let line = number_after(text, "\"line_bearing\"", 90.0);
    // Square line is perpendicular to wind; deviation favours one end.
    let square = (wind_dir + 90.0) % 360.0;
    let mut bias = line - square;
    while bias > 180.0 { bias -= 360.0; } while bias < -180.0 { bias += 360.0; }
    let favoured = if bias.abs() < 2.0 { "square" } else if bias < 0.0 { "pin" } else { "committee boat" };
    let courses = all_numbers(text, "\"course\"");
    let distances = all_numbers(text, "\"distance_nm\"");
    let leg_names = names(text);
    let mut legs = Vec::new();
    for i in 0..courses.len() {
        let angle = angle_diff(courses[i], wind_dir);
        let speed = polar_speed(angle, wind_kn);
        let dist = distances.get(i).cloned().unwrap_or(1.0);
        legs.push(Leg {
            name: leg_names.get(i).cloned().unwrap_or_else(|| format!("leg {}", i + 1)),
            course: courses[i], distance: dist, angle, point: point_of_sail(angle), speed,
            vmg: speed * angle.to_radians().cos().abs(),
            minutes: if speed > 0.0 { 60.0 * dist / speed } else { 0.0 },
        });
    }
    Report { wind_dir, wind_kn, bias_deg: bias, favoured,
        total_nm: legs.iter().map(|l| l.distance).sum(),
        total_min: legs.iter().map(|l| l.minutes).sum(), legs }
}
pub fn report_json(text: &str) -> String {
    let r = analyze(text);
    let legs = r.legs.iter().map(|l| format!("{{\"name\":\"{}\",\"course\":{:.0},\"distance_nm\":{:.2},\"wind_angle\":{:.0},\"point_of_sail\":\"{}\",\"speed_kn\":{:.2},\"vmg_kn\":{:.2},\"minutes\":{:.1}}}",
        l.name, l.course, l.distance, l.angle, l.point, l.speed, l.vmg, l.minutes)).collect::<Vec<_>>().join(",");
    format!("{{\"headline\":\"{} end favoured · {:.0} min\",\"wind_dir\":{:.0},\"wind_kn\":{:.1},\"line_bias_deg\":{:.1},\"favoured_end\":\"{}\",\"legs\":[{}],\"total_nm\":{:.2},\"total_minutes\":{:.1}}}",
        r.favoured, r.total_min, r.wind_dir, r.wind_kn, r.bias_deg, r.favoured, legs, r.total_nm, r.total_min)
}
pub fn report_text(text: &str) -> String {
    let r = analyze(text);
    let mut s = format!("wind {:.0}° at {:.0} kn | line bias {:.1}° | favoured end: {}\n", r.wind_dir, r.wind_kn, r.bias_deg, r.favoured);
    for l in &r.legs {
        s += &format!("{} course {:.0}° {:.2} nm | {} (wind angle {:.0}°) | {:.2} kn, VMG {:.2} kn | {:.1} min\n",
            l.name, l.course, l.distance, l.point, l.angle, l.speed, l.vmg, l.minutes);
    }
    s += &format!("total {:.2} nm in {:.1} min\n", r.total_nm, r.total_min);
    s
}
