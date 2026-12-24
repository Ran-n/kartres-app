/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:34.303542
+ Revised: 	2026/12/24 13:47:23.296567
*/

//! What leaves the app: text to the clipboard, files to the person's downloads, and pages in the browser.

use dioxus::prelude::*;
use kartres_i18n::Lang;

/// The page that says what Kartres keeps about people: in Galician, or in English for every other language.
#[must_use]
pub fn privacy_page(lang: Lang) -> &'static str {
    if lang == Lang::Gl {
        "https://github.com/Ran-n/kartres-app/blob/main/PRIVACY.gl.md"
    } else {
        "https://github.com/Ran-n/kartres-app/blob/main/PRIVACY.md"
    }
}

/// Puts `text` on the clipboard. The page does it, inside the tap that asked.
pub fn copy(text: &str) {
    let text = serde_json::Value::from(text);
    // an old web view has no clipboard of its own, and one without a secure address refuses
    document::eval(&format!(
        "const text = {text};
         const old = () => {{
           const area = document.body.appendChild(document.createElement('textarea'));
           area.value = text; area.select(); document.execCommand('copy'); area.remove();
         }};
         navigator.clipboard ? navigator.clipboard.writeText(text).catch(old) : old();"
    ));
}

/// Opens `url` in the browser. The app's web view hands links to it.
pub fn open_page(url: &str) {
    let url = serde_json::Value::from(url);
    document::eval(&format!(
        "const link = document.body.appendChild(document.createElement('a'));
         link.href = {url}; link.target = '_blank'; link.rel = 'noopener'; link.click(); link.remove();"
    ));
}

/// Saves `text` as `name` in the person's downloads; answers where, or `None` when it can't.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub async fn save_file(name: &str, text: &str) -> Option<String> {
    let (file, body) = (serde_json::Value::from(name), serde_json::Value::from(text));
    // on Android `MainActivity.kt` writes the file; a browser downloads it
    let saved = document::eval(&format!(
        "const name = {file}, text = {body};
         if (window.KartresFiles) return window.KartresFiles.save(name, text);
         const link = document.createElement('a');
         link.href = URL.createObjectURL(new Blob([text], {{type: 'application/json'}}));
         link.download = name; link.click();
         setTimeout(() => URL.revokeObjectURL(link.href), 60000);
         return true;"
    ))
    .join::<bool>()
    .await;
    saved.ok()?.then(|| name.into())
}

/// Saves `text` as `name` in the person's downloads; answers where, or `None` when it can't.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub async fn save_file(name: &str, text: &str) -> Option<String> {
    let path = kartres_paths::free_download(name)?;
    let written = std::fs::write(&path, text);
    written
        .inspect_err(|err| tracing::error!(%err, "the file could not be saved"))
        .ok()
        .map(|()| path.display().to_string())
}
