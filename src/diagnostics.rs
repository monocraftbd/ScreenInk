use std::time::Instant;

pub struct ResourceMonitor {
    last_print: Instant,
    last_ticks: u64,
    last_sample_time: Instant,
    frame_count: u32,
    last_fps_time: Instant,
    current_fps: f32,
}

impl Default for ResourceMonitor {
    fn default() -> Self {
        Self {
            last_print: Instant::now(),
            last_ticks: get_cpu_ticks().unwrap_or(0),
            last_sample_time: Instant::now(),
            frame_count: 0,
            last_fps_time: Instant::now(),
            current_fps: 60.0,
        }
    }
}

impl ResourceMonitor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call this every frame in `app.update()` with the current annotation counts.
    pub fn update(&mut self, stroke_count: usize, total_points: usize) {
        self.frame_count += 1;
        let now = Instant::now();

        // Calculate FPS every 1 second
        let fps_elapsed = now.duration_since(self.last_fps_time).as_secs_f32();
        if fps_elapsed >= 1.0 {
            self.current_fps = self.frame_count as f32 / fps_elapsed;
            self.frame_count = 0;
            self.last_fps_time = now;
        }

        // Print resource usage to terminal every 2 seconds
        let print_elapsed = now.duration_since(self.last_print).as_secs_f64();
        if print_elapsed >= 2.0 {
            let mem_rss = get_rss_mb().unwrap_or(0.0);
            let mem_virtual = get_vmsize_mb().unwrap_or(0.0);

            // Compute CPU usage
            let current_ticks = get_cpu_ticks().unwrap_or(self.last_ticks);
            let ticks_delta = current_ticks.saturating_sub(self.last_ticks);
            let sample_elapsed = now.duration_since(self.last_sample_time).as_secs_f64();

            // Default Linux USER_HZ / clock ticks per second is 100
            let cpu_percent = if sample_elapsed > 0.0 {
                ((ticks_delta as f64 / 100.0) / sample_elapsed) * 100.0
            } else {
                0.0
            };

            self.last_ticks = current_ticks;
            self.last_sample_time = now;
            self.last_print = now;

            println!(
                "\x1b[1;36m[ScreenInk Dev Metrics]\x1b[0m RAM: \x1b[1;32m{:.1} MB\x1b[0m (Virt: {:.1} MB) | CPU: \x1b[1;33m{:.1}%\x1b[0m | FPS: \x1b[1;35m{:.1}\x1b[0m | Annotations: {} strokes ({} pts)",
                mem_rss, mem_virtual, cpu_percent, self.current_fps, stroke_count, total_points
            );
        }
    }
}

#[cfg(target_os = "linux")]
fn get_rss_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if line.starts_with("VmRSS:") {
            let kb: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
            return Some(kb / 1024.0);
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn get_rss_mb() -> Option<f64> {
    None
}

#[cfg(target_os = "linux")]
fn get_vmsize_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if line.starts_with("VmSize:") {
            let kb: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
            return Some(kb / 1024.0);
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn get_vmsize_mb() -> Option<f64> {
    None
}

#[cfg(target_os = "linux")]
fn get_cpu_ticks() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // The executable name is enclosed in parentheses, which might contain spaces
    let after_paren = stat.split(')').nth(1)?;
    let fields: Vec<&str> = after_paren.split_whitespace().collect();
    // After `)`, field index 11 is utime, index 12 is stime
    let utime: u64 = fields.get(11)?.parse().ok()?;
    let stime: u64 = fields.get(12)?.parse().ok()?;
    Some(utime + stime)
}

#[cfg(not(target_os = "linux"))]
fn get_cpu_ticks() -> Option<u64> {
    None
}
