#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod frontend;

use tauri::webview::PageLoadEvent;
use tauri::{LogicalSize, Manager};

#[derive(Default)]
struct LanguagePreference(std::sync::Mutex<Option<String>>);

#[tauri::command]
fn get_saved_language(
    preference: tauri::State<'_, LanguagePreference>,
) -> Result<Option<String>, String> {
    preference
        .0
        .lock()
        .map(|language| language.clone())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn remember_language(
    app: tauri::AppHandle,
    preference: tauri::State<'_, LanguagePreference>,
    language: String,
) -> Result<(), String> {
    if language != "es" && language != "en" {
        return Err("Unsupported language".into());
    }
    let mut current = preference.0.lock().map_err(|error| error.to_string())?;
    if current.as_ref() == Some(&language) {
        return Ok(());
    }
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    std::fs::write(directory.join("language.txt"), &language).map_err(|error| error.to_string())?;
    *current = Some(language);
    Ok(())
}

/// Registers the frontend scripts in dependency order.
fn frontend_plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::<R>::new("startup-loading")
        .js_init_script(frontend::initialization_script())
        .build()
}

// Keep window controls available when WebView2 replaces the site with an error document.
#[cfg(windows)]
fn install_navigation_recovery(
    window: &tauri::WebviewWindow,
    local_url: &tauri::Url,
) -> tauri::Result<()> {
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED,
        NavigationCompletedEventHandler,
    };

    let error_page = local_url
        .join("offline.html")
        .expect("valid local error URL");
    let navigation_window = window.clone();
    window.with_webview(move |webview| {
        let failed_window = navigation_window.clone();
        let handler = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut success = Default::default();
            let mut status = Default::default();
            // SAFETY: WebView2 invokes this handler on its UI thread with valid COM arguments.
            unsafe {
                args.IsSuccess(&mut success)?;
                args.WebErrorStatus(&mut status)?;
            }
            // A new navigation can cancel the previous one; that is not a connection failure.
            if success.as_bool() {
                if let Ok(url) = failed_window.url() {
                    let host = url.host_str().unwrap_or_default();
                    if url.scheme() == "https"
                        && (host == "crunchyroll.com" || host.ends_with(".crunchyroll.com"))
                    {
                        if let Err(error) = failed_window.eval(frontend::LANGUAGE_SCRIPT) {
                            eprintln!("Failed to track the Crunchyroll language: {error}");
                        }
                    }
                }
                return Ok(());
            }
            if status == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED {
                return Ok(());
            }

            match failed_window.url() {
                Ok(url) if url.scheme() == "https" => {
                    let mut target = error_page.clone();
                    target.query_pairs_mut().append_pair("retry", url.as_str());
                    if let Ok(language) = failed_window.state::<LanguagePreference>().0.lock() {
                        if let Some(language) = language.as_deref() {
                            target.query_pairs_mut().append_pair("lang", language);
                        }
                    }
                    if let Err(error) = failed_window.navigate(target) {
                        eprintln!("Failed to show the local recovery page: {error}");
                    }
                }
                Ok(_) => {} // Never redirect a failed local page back to itself.
                Err(error) => eprintln!("Failed to read the failed navigation URL: {error}"),
            }
            Ok(())
        }));
        // SAFETY: with_webview runs on the UI thread and the controller owns this WebView2.
        let registration = unsafe {
            webview.controller().CoreWebView2().and_then(|core| {
                let mut token = 0;
                core.add_NavigationCompleted(&handler, &mut token)?;
                // Suppress the browser error page only after our recovery handler is installed.
                if let Err(error) = core
                    .Settings()
                    .and_then(|settings| settings.SetIsBuiltInErrorPageEnabled(false))
                {
                    eprintln!("Failed to disable the built-in browser error page: {error}");
                }
                Ok(())
            })
        };
        if let Err(error) = registration {
            eprintln!("Failed to install navigation recovery: {error}");
        }
        // Start remotely only after registering the handler, including for offline startup.
        if let Err(error) = navigation_window.navigate(
            "https://www.crunchyroll.com/"
                .parse()
                .expect("valid Crunchyroll URL"),
        ) {
            eprintln!("Failed to navigate to Crunchyroll: {error}");
        }
    })
}

fn main() {
    tauri::Builder::default()
        .manage(LanguagePreference::default())
        .invoke_handler(tauri::generate_handler![
            remember_language,
            get_saved_language
        ])
        .plugin(frontend_plugin())
        .setup(|app| {
            if let Ok(directory) = app.path().app_data_dir() {
                if let Ok(language) = std::fs::read_to_string(directory.join("language.txt")) {
                    if matches!(language.trim(), "es" | "en") {
                        *app.state::<LanguagePreference>().0.lock().unwrap() =
                            Some(language.trim().to_owned());
                    }
                }
            }
            // Size the initial window relative to the active monitor, accounting for DPI.
            const WINDOW_SCREEN_FRACTION: f64 = 0.776;

            let window = app.get_webview_window("main").ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "CrunchyRust main window was not created",
                )
            })?;
            let monitor = window
                .current_monitor()?
                .or(window.primary_monitor()?)
                .ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        "Could not determine a monitor for CrunchyRust",
                    )
                })?;
            let scale_factor = monitor.scale_factor();
            let monitor_size = monitor.size().to_logical::<f64>(scale_factor);
            let window_size = LogicalSize::new(
                (monitor_size.width * WINDOW_SCREEN_FRACTION).round(),
                (monitor_size.height * WINDOW_SCREEN_FRACTION).round(),
            );

            window.set_size(window_size)?;
            window.center()?;
            window.show()?;
            Ok(())
        })
        .on_page_load(|webview, payload| {
            let host = payload.url().host_str().unwrap_or_default();
            // Wait for the local bootstrap document: during setup the URL can still be about:blank.
            if payload.event() == PageLoadEvent::Finished
                && (host == "tauri.localhost"
                    || (payload.url().scheme() == "tauri" && host == "localhost"))
                && matches!(payload.url().path(), "/" | "/index.html")
            {
                if let Some(window) = webview.get_webview_window("main") {
                    #[cfg(windows)]
                    let result = install_navigation_recovery(&window, payload.url());
                    #[cfg(not(windows))]
                    let result = window.navigate("https://www.crunchyroll.com/".parse().unwrap());
                    if let Err(error) = result {
                        eprintln!("Failed to start Crunchyroll navigation: {error}");
                    }
                }
                return;
            }
            // Only modify completed pages hosted by Crunchyroll or its subdomains.
            if payload.event() != PageLoadEvent::Finished
                || (host != "crunchyroll.com" && !host.ends_with(".crunchyroll.com"))
            {
                return;
            }

            #[cfg(not(windows))]
            if let Err(error) = webview.eval(frontend::LANGUAGE_SCRIPT) {
                eprintln!("Failed to track the Crunchyroll language: {error}");
            }

            if let Err(error) = webview.eval(&frontend::window_controls_script()) {
                eprintln!("Failed to install the window drag region: {error}");
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running CrunchyRust");
}

#[cfg(test)]
mod tests {
    #[test]
    fn language_commands_are_allowed_only_for_the_authorized_window_and_origins() {
        let mut context: tauri::Context<tauri::Wry> = tauri::generate_context!();
        let authority = context.runtime_authority_mut();
        for (url, allowed) in [
            ("https://www.crunchyroll.com/", true),
            ("https://crunchyroll.com/es", true),
            ("https://sso.crunchyroll.com/", true),
            ("https://crunchyroll.com.evil.test/", false),
            ("https://example.com/", false),
            ("http://www.crunchyroll.com/", false),
        ] {
            let origin = tauri::ipc::Origin::Remote {
                url: url.parse().unwrap(),
            };
            for command in ["remember_language", "get_saved_language"] {
                assert_eq!(
                    authority
                        .resolve_access(command, "main", "main", &origin)
                        .is_some(),
                    allowed,
                    "Unexpected language permission for {url}",
                );
                assert!(authority
                    .resolve_access(command, "other", "other", &origin)
                    .is_none());
            }
        }
    }
}
