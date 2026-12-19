use std::env;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, TimeZone};

#[cfg(windows)]
mod win {
    use std::ffi::OsStr;
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_LOOP, SND_NODEFAULT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONEXCLAMATION, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
    };

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(once(0)).collect()
    }

    pub fn alert(message: &str) {
        // 循环播放系统「感叹号」提示音，直到弹窗被关闭。
        let alias = wide("SystemExclamation");
        unsafe {
            PlaySoundW(
                alias.as_ptr(),
                0 as _,
                SND_ALIAS | SND_ASYNC | SND_LOOP | SND_NODEFAULT,
            );
        }

        let text = wide(message);
        let caption = wide("闹钟提醒 - Rust Alarm");
        unsafe {
            MessageBoxW(
                0 as _,
                text.as_ptr(),
                caption.as_ptr(),
                MB_OK | MB_ICONEXCLAMATION | MB_TOPMOST | MB_SETFOREGROUND,
            );
        }

        // 停止响铃（传空串 + SND_ASYNC）。
        unsafe {
            PlaySoundW(
                wide("").as_ptr(),
                0 as _,
                SND_ASYNC | SND_NODEFAULT,
            );
        }
    }
}

#[cfg(not(windows))]
mod win {
    pub fn alert(message: &str) {
        println!("\x07[闹钟] {}", message);
    }
}

fn parse_clock(s: &str) -> Option<(u32, u32)> {
    let mut parts = s.trim().split(':');
    let h: u32 = parts.next()?.trim().parse().ok()?;
    let m: u32 = parts.next()?.trim().parse().ok()?;
    if parts.next().is_some() || h > 23 || m > 59 {
        return None;
    }
    Some((h, m))
}

fn parse_delay(s: &str) -> Option<Duration> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let (num, unit) = s.split_at(s.len() - 1);
    let n: u64 = num.parse().ok()?;
    let secs = match unit {
        "s" => n,
        "m" => n.saturating_mul(60),
        "h" => n.saturating_mul(3600),
        _ => return None,
    };
    if secs == 0 {
        return None;
    }
    Some(Duration::from_secs(secs))
}

/// 计算到今天 h:m 的秒数；若该时刻已过，则顺延到明天。
fn seconds_until(h: u32, m: u32) -> Duration {
    let now = Local::now();
    let (y, mo, d) = (now.year(), now.month(), now.day());
    let today = Local.with_ymd_and_hms(y, mo, d, h, m, 0).single();
    let target = match today {
        Some(t) if t > now => t,
        _ => {
            // 今天已过或时间不存在（如夏令时跳变），顺延到明天。
            let tomorrow = now + chrono::Duration::days(1);
            Local.with_ymd_and_hms(tomorrow.year(), tomorrow.month(), tomorrow.day(), h, m, 0)
                .single()
                .unwrap_or(now + chrono::Duration::days(1))
        }
    };
    let secs = (target - now).num_seconds().max(0) as u64;
    Duration::from_secs(secs)
}

fn fmt_duration(d: Duration) -> String {
    let s = d.as_secs();
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let sec = s % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{:02}:{:02}", m, sec)
    }
}

fn usage() {
    println!("Rust Alarm - Windows 命令行闹钟");
    println!();
    println!("用法:");
    println!("  alarm.exe 07:30 \"起床\"           今天 07:30 提醒（已过则顺延到明天）");
    println!("  alarm.exe --in 25m \"休息一下\"     25 分钟后提醒");
    println!("  alarm.exe --in 90s \"水开了\"");
    println!("  alarm.exe --in 2h  \"开会\"");
    println!("  alarm.exe                         交互式输入");
    println!();
    println!("单位: s=秒  m=分  h=小时");
    println!("到点后弹出置顶窗口并循环提示音，点确定即停止。");
}

fn interactive() -> (Duration, String) {
    print!("输入时间 (HH:MM 或 25m / 90s / 2h): ");
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        eprintln!("读取输入失败");
        std::process::exit(1);
    }
    let input = input.trim();

    print!("提醒内容 (回车则默认): ");
    let _ = io::stdout().flush();
    let mut msg = String::new();
    let _ = io::stdin().read_line(&mut msg);
    let msg = msg.trim();

    let wait = if let Some(d) = parse_delay(input) {
        d
    } else if let Some((h, m)) = parse_clock(input) {
        seconds_until(h, m)
    } else {
        eprintln!("无效时间: {}", input);
        std::process::exit(2);
    };

    let label = if msg.is_empty() {
        "时间到了".to_string()
    } else {
        msg.to_string()
    };
    (wait, label)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let (wait, label) = if args.is_empty() {
        interactive()
    } else if args[0] == "-h" || args[0] == "--help" {
        usage();
        return;
    } else if args[0] == "--in" {
        if args.len() < 2 {
            eprintln!("--in 后需要跟时间，例如 --in 25m \"休息\"");
            std::process::exit(2);
        }
        let d = match parse_delay(&args[1]) {
            Some(d) => d,
            None => {
                eprintln!("无效时长: {}  (用 25m / 90s / 2h)", args[1]);
                std::process::exit(2);
            }
        };
        let label = args.get(2).cloned().unwrap_or_else(|| "时间到了".to_string());
        (d, label)
    } else if let Some((h, m)) = parse_clock(&args[0]) {
        let label = args.get(1).cloned().unwrap_or_else(|| "时间到了".to_string());
        (seconds_until(h, m), label)
    } else {
        eprintln!("无法识别参数: {}", args[0]);
        usage();
        std::process::exit(2);
    };

    println!("闹钟已设置: {} 后提醒 [{}]", fmt_duration(wait), label);
    println!("按 Ctrl+C 取消。");

    let start = Instant::now();
    loop {
        let left = wait.saturating_sub(start.elapsed());
        if left.is_zero() {
            break;
        }
        print!("\r剩余 {}   ", fmt_duration(left));
        let _ = io::stdout().flush();
        thread::sleep(Duration::from_millis(500));
    }

    println!("\n\n时间到！");
    win::alert(&label);
}
