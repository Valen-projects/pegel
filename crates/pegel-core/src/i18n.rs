//! Language of the messages from the Rust core (errors, file dialogs).
//!
//! The code contains the German text in [`tr!`](crate::tr). The translations are in the table
//! [`TEXTS`]; the German text is the key. Placeholders such as `{e}` must appear in all
//! languages.
//!
//! The user interface sets the language at startup (command `set_language`). It translates its
//! own texts itself (`ui/js/kernel/i18n.js`). `./tools/check-translations.py` reports anything
//! that is missing.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    German,
    Spanish,
    French,
}

const ALL: [Language; 4] = [Language::English, Language::German, Language::Spanish, Language::French];

/// Selected language (index in [`ALL`]). Without a setting: English.
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Set the language ("en", "de", "es", "fr"). Anything unknown becomes English.
pub fn set_language(id: &str) {
    let n = match id {
        "de" => 1,
        "es" => 2,
        "fr" => 3,
        _ => 0,
    };
    CURRENT.store(n, Ordering::Relaxed);
}

pub fn language() -> Language {
    ALL[CURRENT.load(Ordering::Relaxed) as usize]
}

fn lookup(de: &str, language: Language) -> &str {
    TEXTS.iter().find(|row| row[0] == de).map_or(de, |row| pick(row, language))
}

fn pick(row: &[&'static str; 4], language: Language) -> &'static str {
    match language {
        Language::German => row[0],
        Language::English => row[1],
        Language::Spanish => row[2],
        Language::French => row[3],
    }
}

/// Translation of a fixed text. Unknown texts stay as they are.
pub fn t(de: &str) -> &str {
    lookup(de, language())
}

/// Translation of a text that is in English in the source (the comments in
/// ui/css/themes/default.css).
pub fn from_english(en: &str) -> &str {
    TEXTS.iter().find(|row| row[1] == en).map_or(en, |row| pick(row, language()))
}

/// Like [`t`], then fills in the placeholders `{name}`.
pub fn fill(de: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut rest = t(de);
    let mut out = String::with_capacity(rest.len() + 32);
    // From left to right – inserted text is not searched again.
    while let Some(start) = rest.find('{') {
        let Some(len) = rest[start..].find('}') else { break };
        let name = &rest[start + 1..start + len];
        out.push_str(&rest[..start]);
        match args.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => out.push_str(&value.to_string()),
            None => out.push_str(&rest[start..=start + len]),
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    out
}

/// Translated text: `tr!("Nicht gefunden.")` or `tr!("Fehler ({e}).", e = err)`.
#[macro_export]
macro_rules! tr {
    ($de:literal) => { $crate::i18n::t($de).to_string() };
    ($de:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::fill($de, &[$((stringify!($name), &$value as &dyn std::fmt::Display)),+])
    };
}

/// [German, English, Spanish, French]
#[rustfmt::skip]
const TEXTS: &[[&str; 4]] = &[
    // --- Playback -------------------------------------------------------------
    ["Diese Quelle ist nicht verbunden.", "This source is not connected.", "Esta fuente no está conectada.", "Cette source n’est pas connectée."],
    ["Kein Audio-Ausgabegerät gefunden ({e}).", "No audio output device found ({e}).", "No se encontró ningún dispositivo de audio ({e}).", "Aucun périphérique de sortie audio trouvé ({e})."],
    ["Spulen nicht möglich ({e}).", "Seeking is not possible ({e}).", "No se puede avanzar ni retroceder ({e}).", "Impossible de se déplacer dans le titre ({e})."],
    ["Datei nicht lesbar ({e})", "File cannot be read ({e})", "No se puede leer el archivo ({e})", "Fichier illisible ({e})"],
    ["Format nicht abspielbar ({e})", "Format cannot be played ({e})", "No se puede reproducir este formato ({e})", "Format impossible à lire ({e})"],
    ["unbekannt", "unknown", "desconocido", "inconnu"],
    ["Für dieses Format wird FFmpeg benötigt (Paket „ffmpeg“ installieren).", "This format needs FFmpeg (install the “ffmpeg” package).", "Este formato necesita FFmpeg (instala el paquete «ffmpeg»).", "Ce format nécessite FFmpeg (installez le paquet « ffmpeg »)."],
    ["FFmpeg nicht startbar ({e})", "FFmpeg could not be started ({e})", "No se pudo iniciar FFmpeg ({e})", "Impossible de lancer FFmpeg ({e})"],
    ["FFmpeg-Antwort unlesbar ({e})", "FFmpeg returned an unreadable answer ({e})", "La respuesta de FFmpeg no es legible ({e})", "Réponse de FFmpeg illisible ({e})"],
    ["FFmpeg ohne Ausgabe", "FFmpeg produced no output", "FFmpeg no devolvió datos", "FFmpeg n’a rien renvoyé"],
    ["Ungültige Server-Adresse.", "Invalid server address.", "Dirección del servidor no válida.", "Adresse du serveur non valide."],
    ["Ordner nicht gefunden: {path}", "Folder not found: {path}", "Carpeta no encontrada: {path}", "Dossier introuvable : {path}"],
    ["Kein Ordner: {path}", "Not a folder: {path}", "No es una carpeta: {path}", "Ce n’est pas un dossier : {path}"],

    // --- Jellyfin -------------------------------------------------------------
    ["Anmeldung abgelehnt (Benutzername oder Passwort falsch, oder der Zugang ist abgelaufen).", "Sign-in refused (wrong user name or password, or the session has expired).", "Acceso denegado (usuario o contraseña incorrectos, o la sesión ha caducado).", "Connexion refusée (nom d’utilisateur ou mot de passe incorrect, ou session expirée)."],
    ["Der Server erlaubt das für diesen Benutzer nicht.", "The server does not allow this for this user.", "El servidor no lo permite para este usuario.", "Le serveur ne l’autorise pas pour cet utilisateur."],
    ["Nicht gefunden – ist die Adresse ein Jellyfin-Server?", "Not found – is this the address of a Jellyfin server?", "No encontrado. ¿Es la dirección de un servidor Jellyfin?", "Introuvable – est-ce bien l’adresse d’un serveur Jellyfin ?"],
    ["Der Server antwortet mit Fehler {code}.", "The server answered with error {code}.", "El servidor respondió con el error {code}.", "Le serveur a répondu par l’erreur {code}."],
    ["Der Server antwortet nicht (Zeitüberschreitung).", "The server is not responding (timeout).", "El servidor no responde (tiempo agotado).", "Le serveur ne répond pas (délai dépassé)."],
    ["Server nicht erreichbar ({e}).", "Server cannot be reached ({e}).", "No se puede acceder al servidor ({e}).", "Serveur injoignable ({e})."],
    ["Server-Adresse nicht gefunden.", "Server address not found.", "No se encontró la dirección del servidor.", "Adresse du serveur introuvable."],
    ["Keine Verbindung zum Server.", "No connection to the server.", "Sin conexión con el servidor.", "Pas de connexion au serveur."],
    ["Verbindungsfehler: {e}", "Connection error: {e}", "Error de conexión: {e}", "Erreur de connexion : {e}"],
    ["Bitte die Adresse des Servers angeben.", "Please enter the server address.", "Indica la dirección del servidor.", "Indiquez l’adresse du serveur."],
    ["Unter dieser Adresse antwortet kein Jellyfin-Server.", "No Jellyfin server answers at this address.", "Ningún servidor Jellyfin responde en esta dirección.", "Aucun serveur Jellyfin ne répond à cette adresse."],
    ["Unerwartete Antwort beim Anmelden ({e}).", "Unexpected answer while signing in ({e}).", "Respuesta inesperada al iniciar sesión ({e}).", "Réponse inattendue lors de la connexion ({e})."],
    ["Unerwartete Antwort des Servers ({e}).", "Unexpected answer from the server ({e}).", "Respuesta inesperada del servidor ({e}).", "Réponse inattendue du serveur ({e})."],
    ["Ungültige Kennung.", "Invalid identifier.", "Identificador no válido.", "Identifiant non valide."],
    ["Unbekannter Interpret", "Unknown Artist", "Artista desconocido", "Artiste inconnu"],
    ["Ohne Album", "No Album", "Sin álbum", "Sans album"],
    ["Ordner nicht anlegbar ({e}).", "Folder could not be created ({e}).", "No se pudo crear la carpeta ({e}).", "Impossible de créer le dossier ({e})."],
    ["Der Server erlaubt diesem Benutzer keine Downloads (Einstellung in Jellyfin: „Herunterladen von Medien erlauben“).", "The server does not allow downloads for this user (Jellyfin setting: “Allow media downloads”).", "El servidor no permite descargas a este usuario (se activa en los permisos del usuario en Jellyfin).", "Le serveur n’autorise pas les téléchargements pour cet utilisateur (à activer dans les droits de l’utilisateur sur Jellyfin)."],
    ["Datei nicht anlegbar ({e}).", "File could not be created ({e}).", "No se pudo crear el archivo ({e}).", "Impossible de créer le fichier ({e})."],
    ["Download abgebrochen ({e}).", "Download interrupted ({e}).", "Descarga interrumpida ({e}).", "Téléchargement interrompu ({e})."],
    ["Schreiben fehlgeschlagen ({e}).", "Writing failed ({e}).", "Error al escribir ({e}).", "Échec de l’écriture ({e})."],
    ["Download unvollständig.", "Download incomplete.", "Descarga incompleta.", "Téléchargement incomplet."],
    ["Datei existiert schon.", "File already exists.", "El archivo ya existe.", "Le fichier existe déjà."],
    ["Umbenennen fehlgeschlagen ({e}).", "Renaming failed ({e}).", "Error al cambiar el nombre ({e}).", "Échec du renommage ({e})."],
    ["Unbekannte Quelle.", "Unknown source.", "Fuente desconocida.", "Source inconnue."],
    ["Nicht mit Jellyfin verbunden – offline spielen nur heruntergeladene Titel.", "Not connected to Jellyfin – only downloaded tracks play offline.", "Sin conexión con Jellyfin: solo se reproducen las canciones descargadas.", "Non connecté à Jellyfin – hors ligne, seuls les titres téléchargés sont lus."],
    ["Jellyfin-Server nicht erreichbar – ohne Verbindung spielen nur heruntergeladene Titel.", "Jellyfin server cannot be reached – only downloaded tracks play without a connection.", "No se puede acceder al servidor Jellyfin: sin conexión solo se reproducen las canciones descargadas.", "Serveur Jellyfin injoignable – sans connexion, seuls les titres téléchargés sont lus."],
    ["Nicht angemeldet.", "Not signed in.", "No has iniciado sesión.", "Non connecté."],
    ["Die Jellyfin-Liste wurde gerade neu geladen – bitte noch einmal versuchen.", "The Jellyfin list has just been reloaded – please try again.", "La lista de Jellyfin se acaba de recargar. Inténtalo de nuevo.", "La liste Jellyfin vient d’être rechargée – veuillez réessayer."],
    ["Bitte zuerst einen Download-Ordner festlegen.", "Please choose a download folder first.", "Elige primero una carpeta de descargas.", "Choisissez d’abord un dossier de téléchargement."],
    ["„{title}“: {e}", "“{title}”: {e}", "«{title}»: {e}", "« {title} » : {e}"],
    ["Jellyfin-Titel", "Jellyfin track", "Canción de Jellyfin", "Titre Jellyfin"],

    // --- Library, playlist, dialogs -------------------------------------------
    ["Die Bibliothek wurde gerade neu eingelesen – bitte noch einmal versuchen.", "The library has just been rescanned – please try again.", "La biblioteca se acaba de actualizar. Inténtalo de nuevo.", "La bibliothèque vient d’être relue – veuillez réessayer."],
    ["In der Datei stehen keine Titel.", "The file contains no tracks.", "El archivo no contiene canciones.", "Le fichier ne contient aucun titre."],
    ["Speichern nicht möglich ({e})", "Could not save ({e})", "No se pudo guardar ({e})", "Enregistrement impossible ({e})"],
    ["Musikordner wählen", "Choose music folder", "Elegir carpeta de música", "Choisir un dossier de musique"],
    ["Musikdateien hinzufügen", "Add music files", "Añadir archivos de música", "Ajouter des fichiers audio"],
    ["Musik (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA)", "Music (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA)", "Música (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA)", "Musique (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA)"],
    ["Playlist öffnen", "Open playlist", "Abrir lista de reproducción", "Ouvrir une playlist"],
    ["Playlist speichern", "Save playlist", "Guardar lista de reproducción", "Enregistrer la playlist"],
    ["Playlist (M3U)", "Playlist (M3U)", "Lista de reproducción (M3U)", "Playlist (M3U)"],
    ["Es werden nur Web-Links (http/https) geöffnet.", "Only web links (http/https) can be opened.", "Solo se abren enlaces web (http/https).", "Seuls les liens web (http/https) peuvent être ouverts."],
    ["Updates sind ausgeschaltet.", "Updates are switched off.", "Las actualizaciones están desactivadas.", "Les mises à jour sont désactivées."],
    ["Keine neuere Version gefunden.", "No newer version found.", "No se encontró una versión más reciente.", "Aucune version plus récente trouvée."],

    // --- Skins ----------------------------------------------------------------
    ["Die Datei ist kein gültiger Skin ({e}).", "The file is not a valid skin ({e}).", "El archivo no es un skin válido ({e}).", "Ce fichier n’est pas un skin valide ({e})."],
    ["Die Skin-Datei ist zu groß.", "The skin file is too large.", "El archivo del skin es demasiado grande.", "Le fichier du skin est trop volumineux."],
    ["Die Datei enthält kein main.bmp – das ist kein klassischer Skin.", "The file contains no main.bmp – this is not a classic skin.", "El archivo no contiene main.bmp: no es un skin clásico.", "Le fichier ne contient pas main.bmp – ce n’est pas un skin classique."],
    ["Klassischen Skin einfügen", "Add classic skin", "Añadir skin clásico", "Ajouter un skin classique"],
    ["Klassischer Skin (.wsz, .zip)", "Classic skin (.wsz, .zip)", "Skin clásico (.wsz, .zip)", "Skin classique (.wsz, .zip)"],
    ["Kein klassischer Skin.", "Not a classic skin.", "No es un skin clásico.", "Ce n’est pas un skin classique."],
    ["Ungültiger Skin-Name.", "Invalid skin name.", "Nombre de skin no válido.", "Nom de skin non valide."],
    ["Skin-Ordner nicht anlegbar ({e})", "Skin folder could not be created ({e})", "No se pudo crear la carpeta de skins ({e})", "Impossible de créer le dossier des skins ({e})"],
    ["Vorlage nicht schreibbar ({e})", "Template could not be written ({e})", "No se pudo escribir la plantilla ({e})", "Impossible d’écrire le modèle ({e})"],
    ["beispiel.css", "example.css", "ejemplo.css", "exemple.css"],
    [
"/*
 * Name: Beispiel (Vorlage)
 *
 * So baust du einen eigenen Pegel-Skin:
 *
 * 1. Diese Datei kopieren und umbenennen, z. B. in \"mein-skin.css\".
 * 2. Oben bei \"Name:\" einen eigenen Namen eintragen.
 * 3. Farben ändern. Farben schreibt man z. B. als #ff8800 (Rot, Grün, Blau)
 *    oder rgba(255, 136, 0, 0.5) (mit Durchsichtigkeit).
 *    Zeilen, die du nicht brauchst, darfst du löschen – dann gilt das
 *    Standard-Design.
 * 4. In Pegel: Skin-Knopf im Player → \"Eigene Skins\" → \"Neu laden\",
 *    dann deinen Skin wählen.
 *
 * Bitte nur eigene Ideen verwenden, keine Grafiken oder Designs anderer Programme.
 */",
"/*
 * Name: Example (template)
 *
 * How to make your own Pegel skin:
 *
 * 1. Copy this file and rename it, for example to \"my-skin.css\".
 * 2. Enter a name of your own next to \"Name:\" above.
 * 3. Change the colours. Write them as #ff8800 (red, green, blue)
 *    or rgba(255, 136, 0, 0.5) (with transparency).
 *    You can delete lines you do not need – the default design
 *    is used for them.
 * 4. In Pegel: skin button in the player → \"My skins\" → \"Reload\",
 *    then choose your skin.
 *
 * Please use your own ideas only, not graphics or designs from other programs.
 */",
"/*
 * Name: Ejemplo (plantilla)
 *
 * Cómo crear tu propio skin para Pegel:
 *
 * 1. Copia este archivo y cámbiale el nombre, por ejemplo a \"mi-skin.css\".
 * 2. Escribe un nombre propio arriba, junto a \"Name:\".
 * 3. Cambia los colores. Se escriben como #ff8800 (rojo, verde, azul)
 *    o rgba(255, 136, 0, 0.5) (con transparencia).
 *    Puedes borrar las líneas que no necesites: para ellas se usa
 *    el diseño predeterminado.
 * 4. En Pegel: botón de skins del reproductor → \"Mis skins\" → \"Recargar\",
 *    y elige tu skin.
 *
 * Usa solo ideas propias, no gráficos ni diseños de otros programas.
 */",
"/*
 * Name: Exemple (modèle)
 *
 * Comment créer votre propre skin Pegel :
 *
 * 1. Copiez ce fichier et renommez-le, par exemple en \"mon-skin.css\".
 * 2. Indiquez un nom de votre choix en haut, après \"Name:\".
 * 3. Modifiez les couleurs. Elles s’écrivent #ff8800 (rouge, vert, bleu)
 *    ou rgba(255, 136, 0, 0.5) (avec transparence).
 *    Vous pouvez supprimer les lignes inutiles : le design par défaut
 *    s’applique alors.
 * 4. Dans Pegel : bouton des skins du lecteur → \"Mes skins\" → \"Recharger\",
 *    puis choisissez votre skin.
 *
 * N’utilisez que vos propres idées, pas de graphismes ni de designs d’autres programmes.
 */"],
    // Comments from ui/css/themes/default.css (for the template)
    ["Schriften – nur Systemschriften, damit alles offline funktioniert.", "Fonts – system fonts only, so that everything works offline.", "Tipos de letra: solo los del sistema, para que todo funcione sin conexión.", "Polices – uniquement celles du système, pour que tout fonctionne hors ligne."],
    ["Maße", "Sizes", "Medidas", "Dimensions"],
    ["Breite von Player, Equalizer und Playlist", "width of player, equalizer and playlist", "ancho del reproductor, el ecualizador y la lista", "largeur du lecteur, de l’égaliseur et de la playlist"],
    ["Hintergrund & Text", "Background & text", "Fondo y texto", "Arrière-plan et texte"],
    ["fette Schrift in der Anleitung", "bold text in the manual", "negrita en el manual", "texte en gras dans le manuel"],
    ["Gehäuse", "Window body", "Cuerpo de las ventanas", "Corps des fenêtres"],
    ["Titelleiste", "Title bar", "Barra de título", "Barre de titre"],
    ["Knöpfe", "Buttons", "Botones", "Boutons"],
    ["Schieberegler", "Sliders", "Controles deslizantes", "Curseurs"],
    ["Leuchtanzeige (Display)", "Glowing display", "Pantalla luminosa", "Afficheur lumineux"],
    ["ausgeschaltete Leuchtanzeige", "display lamps that are off", "indicadores apagados", "voyants éteints"],
    ["Visualisierung", "Visualisation", "Visualización", "Visualisation"],
    ["Playlist", "Playlist", "Lista de reproducción", "Playlist"],
    ["laufender Titel, wenn er ausgewählt ist", "current track when it is selected", "canción actual cuando está seleccionada", "titre en cours lorsqu’il est sélectionné"],
    ["Eingabefelder (Suche, Namen)", "Input fields (search, names)", "Campos de texto (búsqueda, nombres)", "Champs de saisie (recherche, noms)"],
    ["Größen-Griff unten rechts", "Resize handle at the bottom right", "Tirador de tamaño abajo a la derecha", "Poignée de redimensionnement en bas à droite"],
];

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text.split('{').skip(1).filter_map(|p| p.split_once('}')).map(|(name, _)| name).collect();
        found.sort_unstable();
        found
    }

    #[test]
    fn table_is_complete() {
        for (i, row) in TEXTS.iter().enumerate() {
            assert!(row.iter().all(|t| !t.trim().is_empty()), "gap at: {}", row[0]);
            assert!(row.iter().all(|t| placeholders(t) == placeholders(row[0])), "placeholders do not match: {}", row[0]);
            assert!(TEXTS[..i].iter().all(|other| other[0] != row[0]), "duplicate: {}", row[0]);
        }
    }

    #[test]
    fn picks_the_language() {
        assert_eq!(lookup("Nicht angemeldet.", Language::English), "Not signed in.");
        assert_eq!(lookup("Nicht angemeldet.", Language::German), "Nicht angemeldet.");
        assert_eq!(lookup("Nicht angemeldet.", Language::French), "Non connecté.");
        assert_eq!(lookup("not in the table", Language::Spanish), "not in the table");
    }

    #[test]
    fn fills_placeholders_once() {
        // Braces in inserted values are left untouched.
        assert_eq!(fill("x {a} y {b} {c}", &[("a", &"{b}"), ("b", &2)]), "x {b} y 2 {c}");
    }
}
