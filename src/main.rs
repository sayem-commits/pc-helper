use std::io::{self, Write};
use std::process::Command;

fn main() {
    println!("=== PC Helper (Rust Lightweight Utility) ===");
    println!("ব্যবহারযোগ্য কমান্ডগুলো:");
    println!("  open chrome      -> Google Chrome চালু করবে");
    println!("  close chrome     -> Google Chrome বন্ধ করবে");
    println!("  vol up           -> ভলিউম বাড়াবে");
    println!("  vol down         -> ভলিউম কমাবে");
    println!("  vol mute         -> ভলিউম মিউট/আনমিউট করবে");
    println!("  bright <0-100>   -> ব্রাইটনেস সেট করবে (যেমন: bright 50)");
    println!("  exit             -> প্রোগ্রাম বন্ধ করবে");
    println!("===========================================\n");

    loop {
        print!("pc-helper > ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("ইনপুট পড়তে সমস্যা হয়েছে।");
            continue;
        }

        let cmd = input.trim().to_lowercase();

        if cmd == "exit" || cmd == "quit" {
            println!("বন্ধ করা হচ্ছে...");
            break;
        } else if cmd == "open chrome" {
            open_chrome();
        } else if cmd == "close chrome" {
            close_chrome();
        } else if cmd == "vol up" {
            change_volume(175);
            println!("ভলিউম বাড়ানো হয়েছে।");
        } else if cmd == "vol down" {
            change_volume(174);
            println!("ভলিউম কমানো হয়েছে।");
        } else if cmd == "vol mute" {
            change_volume(173);
            println!("ভলিউম মিউট/আনমিউট টগল করা হয়েছে।");
        } else if cmd.starts_with("bright ") {
            if let Ok(level) = cmd.replace("bright ", "").trim().parse::<u8>() {
                if level <= 100 {
                    set_brightness(level);
                } else {
                    println!("ব্রাইটনেস 0 থেকে 100 এর মধ্যে হতে হবে।");
                }
            } else {
                println!("সঠিক সংখ্যা দিন। যেমন: bright 60");
            }
        } else if cmd.is_empty() {
            continue;
        } else {
            println!("অজানা কমান্ড! উপরের তালিকা থেকে সঠিক কমান্ড লিখুন।");
        }
    }
}

fn open_chrome() {
    let status = Command::new("cmd")
        .args(["/C", "start", "chrome"])
        .status();
    match status {
        Ok(_) => println!("Chrome চালু করা হচ্ছে..."),
        Err(e) => println!("Chrome চালু করতে সমস্যা: {}", e),
    }
}

fn close_chrome() {
    let status = Command::new("taskkill")
        .args(["/F", "/IM", "chrome.exe"])
        .output();
    match status {
        Ok(out) if out.status.success() => println!("Chrome বন্ধ করা হয়েছে।"),
        _ => println!("Chrome বর্তমানে চালু নেই অথবা বন্ধ করা যায়নি।"),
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
        Ok(out) if out.status.success() => println!("ব্রাইটনেস {}% সেট করা হয়েছে।", level),
        _ => println!("ব্রাইটনেস পরিবর্তন করা যায়নি (ড্রাইভার বা WMI সাপোর্ট চেক করুন)।"),
    }
}
