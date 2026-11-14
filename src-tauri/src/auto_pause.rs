//! Automatisch pausieren, wenn ein anderes Programm abspielt.
//!
//! Pegel beobachtet die anderen Medienspieler im System (unter Linux über
//! MPRIS / D-Bus – dieselbe Schnittstelle, über die auch die Medientasten
//! laufen). Fängt ein anderes Programm an zu spielen (z. B. ein Video im
//! Browser), pausiert Pegel. Hält das andere Programm an oder verschwindet
//! es, spielt Pegel nach kurzer Zeit weiter – aber nur, wenn Pegel selbst
//! pausiert hatte und man inzwischen nichts anderes gedrückt hat.
//!
//! So läuft immer nur eins, und die Medientasten landen beim Richtigen.
//! Abschaltbar in der Oberfläche (Befehl `auto_pause_set`).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use pegel_core::{PlaybackState, PlayerEvent};
use tauri::{AppHandle, State};

/// Wartezeit, bevor Pegel weiterspielt (kurze Pausen beim Spulen im Video überbrücken).
#[cfg(target_os = "linux")]
const RESUME_DELAY: std::time::Duration = std::time::Duration::from_millis(1500);

#[derive(Default)]
struct Inner {
    pegel: Option<PlaybackState>,
    /// Pegel hat sich selbst pausiert und darf später selbst weiterspielen.
    auto_paused: bool,
    /// Spielt gerade ein anderes Programm?
    others_playing: bool,
    /// Zählt Wiederaufnahme-Versuche (ein späterer ersetzt einen früheren).
    resume_ticket: u64,
}

pub struct AutoPause {
    enabled: AtomicBool,
    inner: Mutex<Inner>,
}

pub type SharedAutoPause = Arc<AutoPause>;

impl AutoPause {
    pub fn new() -> SharedAutoPause {
        Arc::new(Self { enabled: AtomicBool::new(true), inner: Mutex::new(Inner::default()) })
    }

    /// Zustand von Pegel mitverfolgen.
    pub fn on_player_event(&self, event: &PlayerEvent) {
        if let PlayerEvent::State { state, .. } = event {
            if let Ok(mut i) = self.inner.lock() {
                i.pegel = Some(*state);
                // Play oder Stop vom Nutzer (oder unser eigenes Weiterspielen):
                // ab jetzt nicht mehr von selbst weiterspielen.
                if *state != PlaybackState::Paused {
                    i.auto_paused = false;
                }
            }
        }
    }
}

/// Ein- oder ausschalten (aus der Oberfläche).
#[tauri::command]
pub fn auto_pause_set(auto: State<'_, SharedAutoPause>, enabled: bool) {
    auto.enabled.store(enabled, Ordering::Relaxed);
    if !enabled {
        if let Ok(mut i) = auto.inner.lock() {
            i.auto_paused = false;
        }
    }
}

/// Beobachtung starten (läuft im Hintergrund, bis Pegel endet).
#[cfg(target_os = "linux")]
pub fn start(app: &AppHandle, auto: SharedAutoPause) {
    let app = app.clone();
    std::thread::Builder::new()
        .name("pegel-auto-pause".into())
        .spawn(move || {
            if let Err(e) = linux::watch(app, auto) {
                eprintln!("[pegel] Andere Medienspieler nicht beobachtbar: {e}");
            }
        })
        .ok();
}

#[cfg(not(target_os = "linux"))]
pub fn start(_app: &AppHandle, _auto: SharedAutoPause) {}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashMap;
    use std::sync::atomic::Ordering;

    use tauri::{AppHandle, Manager};
    use zbus::blocking::fdo::DBusProxy;
    use zbus::blocking::{Connection, MessageIterator, Proxy};
    use zbus::message::Type;
    use zbus::zvariant::OwnedValue;
    use zbus::MatchRule;

    use super::{PlaybackState, SharedAutoPause, RESUME_DELAY};
    use crate::state::AppState;

    const PREFIX: &str = "org.mpris.MediaPlayer2.";
    const OWN_NAME: &str = "org.mpris.MediaPlayer2.pegel";
    const PATH: &str = "/org/mpris/MediaPlayer2";
    const PLAYER_IFACE: &str = "org.mpris.MediaPlayer2.Player";

    /// Stand der anderen Spieler: eindeutiger Bus-Name → "Playing"/"Paused"/"Stopped"
    struct Players {
        status: HashMap<String, String>,
        own: Option<String>,
    }

    fn status_of(conn: &Connection, dest: &str) -> Option<String> {
        let proxy = Proxy::new(conn, dest.to_string(), PATH, PLAYER_IFACE).ok()?;
        proxy.get_property::<String>("PlaybackStatus").ok()
    }

    pub fn watch(app: AppHandle, auto: SharedAutoPause) -> zbus::Result<()> {
        let conn = Connection::session()?;
        let dbus = DBusProxy::new(&conn)?;

        // Erst die Regeln, dann der Anfangszustand – so geht nichts verloren.
        let props = MatchRule::builder()
            .msg_type(Type::Signal)
            .interface("org.freedesktop.DBus.Properties")?
            .member("PropertiesChanged")?
            .path(PATH)?
            .build();
        let owners = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")?
            .interface("org.freedesktop.DBus")?
            .member("NameOwnerChanged")?
            .arg0ns(PREFIX.trim_end_matches('.'))?
            .build();
        let props_iter = MessageIterator::for_match_rule(props, &conn, Some(64))?;
        let owners_iter = MessageIterator::for_match_rule(owners, &conn, Some(64))?;

        let mut players = Players { status: HashMap::new(), own: None };
        for name in dbus.list_names()? {
            let name = name.as_str();
            if !name.starts_with(PREFIX) {
                continue;
            }
            let Ok(owner) = dbus.get_name_owner(name.try_into()?) else { continue };
            let owner = owner.as_str().to_string();
            if name == OWN_NAME {
                players.own = Some(owner.clone());
            }
            if let Some(s) = status_of(&conn, &owner) {
                players.status.insert(owner, s);
            }
        }
        let players = std::sync::Arc::new(std::sync::Mutex::new(players));
        evaluate(&app, &auto, &players);

        // Spieler kommen und gehen (z. B. Browser-Tab geschlossen).
        {
            let (app, auto, players, conn) = (app.clone(), auto.clone(), players.clone(), conn.clone());
            std::thread::Builder::new()
                .name("pegel-auto-pause-owners".into())
                .spawn(move || {
                    for msg in owners_iter {
                        let Ok(msg) = msg else { continue };
                        let Ok((name, old, new)) = msg.body().deserialize::<(String, String, String)>() else { continue };
                        {
                            let Ok(mut p) = players.lock() else { break };
                            if !old.is_empty() {
                                p.status.remove(&old);
                            }
                            if !new.is_empty() {
                                if name == OWN_NAME {
                                    p.own = Some(new.clone());
                                }
                                if let Some(s) = status_of(&conn, &new) {
                                    p.status.insert(new, s);
                                }
                            }
                        }
                        evaluate(&app, &auto, &players);
                    }
                })
                .ok();
        }

        // Abspiel-Zustand der Spieler
        for msg in props_iter {
            let Ok(msg) = msg else { continue };
            let header = msg.header();
            let Some(sender) = header.sender().map(|s| s.as_str().to_string()) else { continue };
            let Ok((iface, changed, _)) = msg.body().deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>() else {
                continue;
            };
            if iface != PLAYER_IFACE {
                continue;
            }
            let Some(value) = changed.get("PlaybackStatus") else { continue };
            let Ok(status) = String::try_from(value.clone()) else { continue };
            {
                let Ok(mut p) = players.lock() else { break };
                p.status.insert(sender, status);
            }
            evaluate(&app, &auto, &players);
        }
        Ok(())
    }

    /// Entscheiden, ob Pegel pausieren oder weiterspielen soll.
    fn evaluate(app: &AppHandle, auto: &SharedAutoPause, players: &std::sync::Arc<std::sync::Mutex<Players>>) {
        let others = {
            let Ok(p) = players.lock() else { return };
            p.status.iter().any(|(name, s)| Some(name) != p.own.as_ref() && s == "Playing")
        };
        let enabled = auto.enabled.load(Ordering::Relaxed);
        let Ok(mut i) = auto.inner.lock() else { return };
        let was = i.others_playing;
        i.others_playing = others;
        if !enabled || was == others {
            return;
        }
        if others {
            // Ein anderes Programm hat angefangen → Pegel pausiert (wenn es spielt).
            if i.pegel == Some(PlaybackState::Playing) {
                i.auto_paused = true;
                i.resume_ticket += 1;
                drop(i);
                app.state::<AppState>().player.pause();
            }
        } else if i.auto_paused {
            // Alle anderen sind still → gleich weiterspielen, wenn es so bleibt.
            i.resume_ticket += 1;
            let ticket = i.resume_ticket;
            drop(i);
            let (app, auto) = (app.clone(), auto.clone());
            std::thread::spawn(move || {
                std::thread::sleep(RESUME_DELAY);
                let Ok(mut i) = auto.inner.lock() else { return };
                let still = i.resume_ticket == ticket
                    && i.auto_paused
                    && !i.others_playing
                    && i.pegel == Some(PlaybackState::Paused)
                    && auto.enabled.load(Ordering::Relaxed);
                if still {
                    i.auto_paused = false;
                    drop(i);
                    app.state::<AppState>().player.play();
                }
            });
        }
    }
}
