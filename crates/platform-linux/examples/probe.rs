//! Sonda manual del adaptador de Hyprland para comprobarlo en vivo.

#[cfg(target_os = "linux")]
mod probe {
    use std::io::{self, BufRead};
    use std::thread;
    use std::time::Duration;

    use dofustabs_core::{
        GlobalShortcuts, KeyChord, PlatformError, Rect, Shortcut, ShortcutAction, WindowSystem,
    };
    use dofustabs_platform_linux::{Hyprland, HyprlandOptions, ShortcutCommands};

    const MAIN_TITLE: &str = "DofusTabs";
    const USAGE: &str = "uso: probe [--pid <pid>] <orden>
  list
  rect <pid>
  dock <dirección> <x> <y> <ancho> <alto> [focus]
  hide <dirección>
  release <dirección>
  release-all
  events [segundos]
  bind <combinación> <comando de shell>
  unbind
  shell";

    type Outcome = Result<(), String>;

    pub fn run() {
        let mut words: Vec<String> = std::env::args().skip(1).collect();
        let mut pid = std::process::id();
        if words.first().is_some_and(|word| word == "--pid") {
            pid = words.get(1).and_then(|word| word.parse().ok()).unwrap_or(0);
            words.drain(..2.min(words.len()));
        }
        let outcome = connect(pid, "true").and_then(|hyprland| match words.first() {
            Some(word) if word == "shell" => shell(&hyprland),
            _ => order(&hyprland, &words),
        });
        if let Err(message) = outcome {
            eprintln!("{message}");
            std::process::exit(1);
        }
    }

    fn connect(pid: u32, command: &str) -> Result<Hyprland, String> {
        let options = HyprlandOptions {
            app_pid: pid,
            main_title: MAIN_TITLE.to_owned(),
            commands: ShortcutCommands {
                previous: command.to_owned(),
                next: command.to_owned(),
                primary: command.to_owned(),
            },
        };
        Hyprland::connect(options).map_err(text)
    }

    // Una orden por línea con el mismo adaptador
    fn shell(hyprland: &Hyprland) -> Outcome {
        for line in io::stdin().lock().lines() {
            let line = line.map_err(|error| error.to_string())?;
            let words: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
            if words.is_empty() {
                continue;
            }
            match order(hyprland, &words) {
                Ok(()) => println!("ok: {line}"),
                Err(message) => println!("error: {line}: {message}"),
            }
        }
        Ok(())
    }

    fn order(hyprland: &Hyprland, words: &[String]) -> Outcome {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        match words.as_slice() {
            ["list"] => list(hyprland),
            ["rect", pid] => rect(number(pid)?),
            ["dock", address, x, y, width, height, rest @ ..] => {
                let area = Rect {
                    x: number(x)?,
                    y: number(y)?,
                    width: number(width)?,
                    height: number(height)?,
                };
                match rest {
                    ["focus"] => hyprland.dock(address, area).map_err(text),
                    _ => hyprland.place(address, area).map_err(text),
                }
            }
            ["hide", address] => hyprland.hide(address).map_err(text),
            ["release", address] => hyprland.release(address).map_err(text),
            ["release-all"] => hyprland.release_all().map_err(text),
            ["events"] => events(hyprland, None),
            ["events", seconds] => events(hyprland, Some(number(seconds)?)),
            ["bind", keys, command @ ..] if !command.is_empty() => bind(keys, &command.join(" ")),
            ["unbind"] => hyprland.unregister().map_err(text),
            _ => Err(USAGE.to_owned()),
        }
    }

    fn list(hyprland: &Hyprland) -> Outcome {
        for window in hyprland.game_windows().map_err(text)? {
            println!(
                "{} pid={} class={} title={}",
                window.id, window.pid, window.class, window.title
            );
        }
        Ok(())
    }

    fn rect(pid: u32) -> Outcome {
        match connect(pid, "true")?.main_window_rect().map_err(text)? {
            Some(rect) => println!("{} {} {} {}", rect.x, rect.y, rect.width, rect.height),
            None => println!("sin ventana principal"),
        }
        Ok(())
    }

    // Eventos en pantalla hasta la parada o el fin del flujo
    fn events(hyprland: &Hyprland, seconds: Option<u64>) -> Outcome {
        let (lines, stopper) = hyprland.open_events().map_err(text)?;
        thread::scope(|scope| {
            let reader = scope.spawn(|| hyprland.watch(lines, |event| println!("{event:?}")));
            if let Some(seconds) = seconds {
                thread::sleep(Duration::from_secs(seconds));
                stopper.stop();
            }
            let outcome = reader.join().map_err(|_| "lector caído".to_owned())?;
            println!("fin de eventos");
            outcome.map_err(text)
        })
    }

    fn bind(keys: &str, command: &str) -> Outcome {
        let shortcut = Shortcut {
            action: ShortcutAction::Next,
            chord: chord(keys),
        };
        connect(std::process::id(), command)?
            .register(&[shortcut])
            .map_err(text)
    }

    // Combinación escrita como Meta+Ctrl+Alt+F12
    fn chord(keys: &str) -> KeyChord {
        let mut chord = KeyChord::default();
        for part in keys.split('+') {
            match part.to_lowercase().as_str() {
                "ctrl" => chord.ctrl = true,
                "alt" => chord.alt = true,
                "shift" => chord.shift = true,
                "meta" | "super" => chord.meta = true,
                _ => chord.key = part.to_owned(),
            }
        }
        chord
    }

    fn number<N: std::str::FromStr>(word: &str) -> Result<N, String> {
        word.parse()
            .map_err(|_| format!("número no válido: {word}"))
    }

    fn text(error: PlatformError) -> String {
        error.to_string()
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    probe::run();
}
