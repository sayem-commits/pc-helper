use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

fn main() {
    println!("=== PC Helper (Rust Lightweight Utility + Music Player) ===");
    println!("Available commands:");
    println!("  open chrome            -> Open Google Chrome");
    println!("  close chrome           -> Close Google Chrome");
    println!("  vol up                 -> Increase volume");
    println!("  vol down               -> Decrease volume");
    println!("  vol mute               -> Toggle mute/unmute");
    println!("  bright <0-100>         -> Set brightness (e.g. bright 50)");
    println!("  play <file_or_folder>  -> Play audio file or folder");
    println!("  pause                  -> Toggle play/pause media");
    println!("  stop music             -> Stop media player");
    println!("  voice                  -> Listen for one offline voice command");
    println!("  exit                   -> Exit program");
    println!("==========================================================\n");

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--voice") {
        handle_voice_once();
    }

    loop {
        print!("pc-helper > ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Failed to read input.");
            continue;
        }

        let raw_line = input.trim().to_string();
        let cmd = raw_line.to_lowercase();

        if cmd == "exit" || cmd == "quit" {
            println!("Exiting...");
            break;
        } else if cmd == "voice" {
            handle_voice_once();
        } else {
            run_command(&raw_line, &cmd);
        }
    }
}

fn handle_voice_once() {
    println!("Listening (speak a command)...");
    match listen_voice_command() {
        Ok(spoken) => {
            let cleaned = spoken.trim().to_lowercase();
            if cleaned.is_empty() {
                println!("No speech detected.");
            } else {
                println!("Heard: \"{}\"", cleaned);
                run_command(&cleaned, &cleaned);
            }
        }
        Err(err) => {
            println!("Voice recognition error: {}", err);
        }
    }
}

fn listen_voice_command() -> Result<String, String> {
    let ps_script = r#"
Add-Type -AssemblyName System.Speech
$rec = New-Object System.Speech.Recognition.SpeechRecognizer
$text = ""
try {
    $result = $rec.Recognize([TimeSpan]::FromSeconds(5))
    if ($null -ne $result -and $result.Confidence -ge 0.25) {
        $text = $result.Text
    }
} finally {
    $rec.Dispose()
}
Write-Output $text
"#;

    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            ps_script,
        ])
        .output()
        .map_err(|e| format!("Failed to start PowerShell: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Speech recognizer failed.".to_string()
        } else {
            stderr
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn run_command(raw_cmd: &str, cmd: &str) {
    if cmd.is_empty() {
        return;
    }

    if cmd == "open chrome" || cmd.contains("open chrome") || cmd.contains("launch chrome") {
        open_chrome();
    } else if cmd == "close chrome" || cmd.contains("close chrome") || cmd.contains("kill chrome") {
        close_chrome();
    } else if cmd == "vol up" || cmd.contains("volume up") || cmd.contains("increase volume") {
        change_volume(175);
        println!("Volume increased.");
    } else if cmd == "vol down" || cmd.contains("volume down") || cmd.contains("decrease volume") {
        change_volume(174);
        println!("Volume decreased.");
    } else if cmd == "vol mute" || cmd.contains("mute") || cmd.contains("unmute") {
        change_volume(173);
        println!("Volume mute toggled.");
    } else if cmd.starts_with("bright ") || cmd.contains("brightness") {
        let digits: String = cmd.chars().filter(|c| c.is_ascii_digit()).collect();
        if let Ok(level) = digits.parse::<u8>() {
            if level <= 100 {
                set_brightness(level);
            } else {
                println!("Brightness must be between 0 and 100.");
            }
        } else {
            println!("Enter a valid number (0-100). Example: bright 60");
        }
    } else if cmd.starts_with("play ") {
        let target = raw_cmd[5..].trim().trim_matches('"');
        play_media(target);
    } else if cmd == "pause" || cmd.contains("pause music") || cmd.contains("resume music") {
        change_volume(179); // VK_MEDIA_PLAY_PAUSE
        println!("Media play/pause toggled.");
    } else if cmd == "stop music" || cmd.contains("stop music") {
        stop_media();
    } else {
        println!("Unknown command: \"{}\"", raw_cmd);
    }
}

fn play_media(target: &str) {
    if target.is_empty() {
        println!("Provide a file or folder path. Example: play D:\\Music\\song.mp3");
        return;
    }

    let path = Path::new(target);
    if !path.exists() {
        println!("Path not found: {}", target);
        return;
    }

    let status = Command::new("cmd")
        .args(["/C", "start", "", target])
        .status();

    match status {
        Ok(_) => println!("Playing: {}", target),
        Err(e) => println!("Failed to play media: {}", e),
    }
}

fn stop_media() {
    // Sends VK_MEDIA_STOP (178) and closes Windows Media Player if open
    change_volume(178);
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "wmplayer.exe"])
        .output();
    println!("Stopped media playback.");
}

fn open_chrome() {
    let status = Command::new("cmd")
        .args(["/C", "start", "chrome"])
        .status();
    match status {
        Ok(_) => println!("Launching Chrome..."),
        Err(e) => println!("Failed to launch Chrome: {}", e),
    }
}

fn close_chrome() {
    let status = Command::new("taskkill")
        .args(["/F", "/IM", "chrome.exe"])
        .output();
    match status {
        Ok(out) if out.status.success() => println!("Chrome closed."),
        _ => println!("Chrome is not running or could not be closed."),
    }
}

fn change_volume(vk_code: u8) {
    let ps_cmd = format!(
        "(New-Object -ComObject WScript.Shell).SendKeys([char]{})",
        vk_code
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
        .output();
}

fn set_brightness(level: u8) {
    let ps_cmd = format!(
        "(Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightnessMethods).WmiSetBrightness(1,{})",
        level
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
        .output();

    match output {
        Ok(out) if out.status.success() => println!("Brightness set to {}%.", level),
        _ => println!("Could not change brightness (check display driver or WMI support)."),
    }
}
