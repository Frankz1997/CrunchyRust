#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::webview::PageLoadEvent;
use tauri::{LogicalSize, Manager};

// Displays a temporary glass-style loading overlay during the first app load.
const STARTUP_LOADING_SCRIPT: &str = r#"
(() => {
    const hostname = location.hostname.toLowerCase();
    if (hostname !== 'crunchyroll.com' && !hostname.endsWith('.crunchyroll.com')) return;

    // Keep the overlay limited to one appearance per WebView session.
    const storageKey = 'crunchyrust-startup-loading-shown';
    if (sessionStorage.getItem(storageKey)) return;
    sessionStorage.setItem(storageKey, 'true');

    const removeLoadingScreen = () => {
        document.getElementById('crunchyrust-startup-loading')?.remove();
        document.getElementById('crunchyrust-startup-loading-style')?.remove();
    };

    // Let the otherwise blank top strip drag the undecorated Tauri window.
    document.addEventListener('mousedown', (event) => {
        const loadingScreen = document.getElementById('crunchyrust-startup-loading');
        if (
            !loadingScreen ||
            event.button !== 0 ||
            (event.detail !== 1 && event.detail !== 2) ||
            event.clientY > 48 ||
            event.clientX >= window.innerWidth - 10
        ) {
            return;
        }

        const target = event.composedPath().find((node) =>
            node instanceof HTMLElement && loadingScreen.contains(node)
        );
        if (!target) return;

        target.setAttribute('data-tauri-drag-region', 'deep');
        setTimeout(() => target.removeAttribute('data-tauri-drag-region'), 0);
    }, true);

    // Build the overlay only after the document has its root and head elements.
    const installLoadingScreen = () => {
        if (!document.documentElement || !document.head) return false;

        const style = document.createElement('style');
        style.id = 'crunchyrust-startup-loading-style';
        style.textContent = `
            #crunchyrust-startup-loading {
                position: fixed;
                inset: 0;
                z-index: 2147483647;
                display: flex;
                flex-direction: column;
                align-items: center;
                justify-content: center;
                gap: 16px;
                background: rgba(15, 15, 15, 0.42);
                backdrop-filter: blur(14px) saturate(120%);
                -webkit-backdrop-filter: blur(14px) saturate(120%);
                color: #f2f2f2;
                font: 16px system-ui, sans-serif;
            }
            #crunchyrust-startup-loading-spinner {
                width: 32px;
                height: 32px;
                border: 3px solid #444;
                border-top-color: #f47521;
                border-radius: 50%;
                animation: crunchyrust-loading-spin 0.8s linear infinite;
            }
            @keyframes crunchyrust-loading-spin {
                to { transform: rotate(360deg); }
            }
            @media (prefers-reduced-motion: reduce) {
                #crunchyrust-startup-loading-spinner {
                    animation: none;
                }
            }
        `;

        const loadingScreen = document.createElement('div');
        loadingScreen.id = 'crunchyrust-startup-loading';
        loadingScreen.setAttribute('role', 'status');
        loadingScreen.setAttribute('aria-live', 'polite');

        const spinner = document.createElement('div');
        spinner.id = 'crunchyrust-startup-loading-spinner';
        spinner.setAttribute('aria-hidden', 'true');
        const label = document.createElement('span');
        label.textContent = 'Cargando Crunchyroll...';
        loadingScreen.append(spinner, label);

        document.head.appendChild(style);
        document.documentElement.appendChild(loadingScreen);
        return true;
    };

    // The init script can run before the document is ready; retry until it can install.
    if (!installLoadingScreen()) {
        const observer = new MutationObserver(() => {
            if (installLoadingScreen()) observer.disconnect();
        });
        observer.observe(document, { childList: true, subtree: true });
    }

    // Prevent a stuck overlay if the remote page does not finish loading normally.
    setTimeout(removeLoadingScreen, 15000);
})();
"#;

// Applies player-specific layout and top-bar behavior on episode watch routes.
const WATCH_PAGE_SCRIPT: &str = r#"
(() => {
    const hostname = location.hostname.toLowerCase();
    if (hostname !== 'crunchyroll.com' && !hostname.endsWith('.crunchyroll.com')) return;

    // Expand the player to the viewport and hide the page header until requested.
    const styleText = `
        html.crunchyrust-watch-mode [class*="app-layout__content"] {
            position: relative !important;
            top: -60px !important;
            margin-bottom: -60px !important;
        }
        html.crunchyrust-watch-mode .video-player-wrapper {
            position: relative !important;
            display: block !important;
            width: 100vw !important;
            height: 100vh !important;
            min-height: 100vh !important;
            max-height: 100vh !important;
            margin: 0 calc((100% - 100vw) / 2) !important;
            padding: 0 !important;
            overflow: hidden !important;
        }
        html.crunchyrust-watch-mode .video-player-spacer {
            display: none !important;
        }
        html.crunchyrust-watch-mode #player-container {
            position: absolute !important;
            inset: 0 !important;
            width: 100% !important;
            height: 100% !important;
            min-height: 0 !important;
            max-height: none !important;
        }
        html.crunchyrust-watch-mode .bitmovinplayer-container,
        html.crunchyrust-watch-mode .katamariDesktop {
            width: 100% !important;
            height: 100% !important;
            min-height: 0 !important;
            max-height: none !important;
        }
        html.crunchyrust-watch-mode header .header-content {
            z-index: 10000 !important;
            transform: translateY(-100%) !important;
            transition: transform 180ms ease-out !important;
        }
        html.crunchyrust-watch-mode.crunchyrust-player-header-visible header .header-content {
            transform: translateY(0) !important;
        }
        @media (prefers-reduced-motion: reduce) {
            html.crunchyrust-watch-mode header .header-content {
                transition: none !important;
            }
        }
    `;

    const install = () => {
        const root = document.documentElement;
        if (!root) return false;

        // Crunchyroll navigation is client-side, so determine mode from the current URL.
        const updateWatchMode = () => {
            const isWatchPage = /(?:^|\/)watch(?:\/|$)/i.test(location.pathname);
            const wasWatchPage = root.classList.contains('crunchyrust-watch-mode');
            root.classList.toggle('crunchyrust-watch-mode', isWatchPage);
            if (isWatchPage && !wasWatchPage) window.scrollTo(0, 0);
            if (!isWatchPage) {
                root.classList.remove('crunchyrust-player-header-visible');
            }
        };

        if (root.dataset.crunchyrustWatchPageScript !== 'installed') {
            root.dataset.crunchyrustWatchPageScript = 'installed';
            // Separate reveal and hide thresholds to avoid flicker near the edge.
            const headerRevealZone = 80;
            const headerHideZone = 120;
            const hidePlayerHeader = () => {
                root.classList.remove('crunchyrust-player-header-visible');
            };

            document.addEventListener('mousemove', (event) => {
                if (!root.classList.contains('crunchyrust-watch-mode')) return;
                if (event.clientY <= headerRevealZone) {
                    root.classList.add('crunchyrust-player-header-visible');
                } else if (event.clientY > headerHideZone) {
                    hidePlayerHeader();
                }
            });
            document.addEventListener('mouseout', (event) => {
                if (!event.relatedTarget) hidePlayerHeader();
            });
            window.addEventListener('blur', hidePlayerHeader);
            document.addEventListener('focusin', () => {
                if (root.classList.contains('crunchyrust-watch-mode')) {
                    root.classList.add('crunchyrust-player-header-visible');
                }
            });

            // Track SPA route changes as well as browser back/forward navigation.
            for (const method of ['pushState', 'replaceState']) {
                const original = window.history[method];
                window.history[method] = function (...args) {
                    const result = original.apply(this, args);
                    updateWatchMode();
                    return result;
                };
            }
            window.addEventListener('popstate', updateWatchMode);
        }

        // Install CSS once even if install() is retried while the document initializes.
        if (!document.getElementById('crunchyrust-watch-page-style')) {
            const style = document.createElement('style');
            style.id = 'crunchyrust-watch-page-style';
            style.textContent = styleText;
            (document.head || root).appendChild(style);
        }
        updateWatchMode();
        return true;
    };

    // Retry if the init script ran before the document root was created.
    if (!install()) {
        const observer = new MutationObserver(() => {
            if (install()) observer.disconnect();
        });
        observer.observe(document, { childList: true, subtree: true });
    }
})();
"#;

/// Registers the JavaScript that provides the startup overlay and watch-page layout.
fn startup_loading_plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::<R>::new("startup-loading")
        .js_init_script(format!("{STARTUP_LOADING_SCRIPT}\n{WATCH_PAGE_SCRIPT}"))
        .build()
}

fn main() {
    tauri::Builder::default()
        .plugin(startup_loading_plugin())
        .setup(|app| {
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
            // Only modify completed pages hosted by Crunchyroll or its subdomains.
            let host = payload.url().host_str().unwrap_or_default();
            if payload.event() != PageLoadEvent::Finished
                || (host != "crunchyroll.com" && !host.ends_with(".crunchyroll.com"))
            {
                return;
            }

            if let Err(error) = webview.eval(
                r#"
                (() => {
                    // Prefer the page locale, then its URL locale, then the browser preference.
                    const getTooltipLabels = () => {
                        const translations = {
                            en: {
                                close: 'Close CrunchyRust',
                                back: 'Previous page',
                                forward: 'Next page'
                            },
                            es: {
                                close: 'Cerrar CrunchyRust',
                                back: 'Página anterior',
                                forward: 'Página siguiente'
                            }
                        };
                        const urlLanguage = window.location.pathname
                            .split('/')
                            .filter(Boolean)[0] || '';
                        const candidates = [
                            document.documentElement.lang,
                            urlLanguage,
                            ...(navigator.languages || []),
                            navigator.language
                        ];
                        for (const candidate of candidates) {
                            const language = candidate
                                .trim()
                                .toLowerCase()
                                .replace('_', '-')
                                .split('-')[0];
                            if (translations[language]) return translations[language];
                        }
                        return translations.es;
                    };
                    const tooltipLabels = getTooltipLabels();
                    const dragAttribute = 'data-tauri-drag-region';
                    const clickableTags = new Set([
                        'A', 'BUTTON', 'INPUT', 'SELECT', 'TEXTAREA', 'LABEL', 'SUMMARY'
                    ]);
                    const interactiveRoles = new Set([
                        'button', 'link', 'menuitem', 'tab', 'checkbox',
                        'radio', 'switch', 'option'
                    ]);

                    // Suppress the WebView's default right-click context menu.
                    document.addEventListener('contextmenu', (event) => {
                        event.preventDefault();
                    }, true);

                    // Make non-interactive space in the top strip a drag handle.
                    document.addEventListener('mousedown', (event) => {
                        if (
                            event.button !== 0 ||
                            (event.detail !== 1 && event.detail !== 2) ||
                            event.clientY > 48 ||
                            event.clientX >= window.innerWidth - 10
                        ) {
                            return;
                        }

                        const path = event.composedPath();
                        const isInteractive = path.some((node) =>
                            node instanceof HTMLElement && (
                                clickableTags.has(node.tagName) ||
                                (node.isContentEditable) ||
                                (node.hasAttribute('tabindex') && node.getAttribute('tabindex') !== '-1') ||
                                interactiveRoles.has(node.getAttribute('role'))
                            )
                        );
                        if (isInteractive) return;

                        const target = path.find((node) => node instanceof HTMLElement);
                        if (!target) return;

                        target.setAttribute(dragAttribute, 'deep');
                        setTimeout(() => target.removeAttribute(dragAttribute), 0);
                    }, true);

                    document.getElementById('crunchyrust-startup-loading')?.remove();
                    document.getElementById('crunchyrust-startup-loading-style')?.remove();

                    // Shared close action and accessible label for both close-button layouts.
                    const createCloseButton = (className) => {
                        const button = document.createElement('button');
                        button.type = 'button';
                        button.className = className;
                        button.setAttribute('aria-label', tooltipLabels.close);
                        button.title = tooltipLabels.close;
                        button.innerHTML = `
                            <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
                                <path d="M6 6l12 12M18 6L6 18" stroke="currentColor"
                                    stroke-width="2" stroke-linecap="round" />
                            </svg>
                        `;
                        button.addEventListener('click', async (event) => {
                            event.preventDefault();
                            event.stopPropagation();

                            const tauriWindow = window.__TAURI__?.window;
                            if (!tauriWindow?.getCurrentWindow) {
                                console.error('CrunchyRust close API is unavailable.');
                                return;
                            }

                            try {
                                await tauriWindow.getCurrentWindow().close();
                            } catch (error) {
                                console.error('Failed to close CrunchyRust:', error);
                            }
                        });
                        return button;
                    };

                    // Authentication and landing pages may not use the main site header.
                    const installFloatingCloseButton = () => {
                        const existingButton = document.querySelector(
                            '[data-crunchyrust-floating-close="true"]'
                        );
                        if (existingButton) return true;
                        if (!document.body && !document.documentElement) return false;

                        const styleId = 'crunchyrust-floating-close-style';
                        if (!document.getElementById(styleId)) {
                            const style = document.createElement('style');
                            style.id = styleId;
                            style.textContent = `
                                .crunchyrust-floating-close {
                                    position: fixed;
                                    top: 12px;
                                    left: 12px;
                                    z-index: 2147483647;
                                    display: grid;
                                    width: 32px;
                                    height: 32px;
                                    padding: 0;
                                    place-items: center;
                                    border: 1px solid transparent;
                                    border-radius: 50%;
                                    background: rgba(24, 24, 24, 0.88);
                                    color: #f2f2f2;
                                    cursor: pointer;
                                    transition:
                                        background-color 180ms ease,
                                        border-color 180ms ease;
                                }
                                .crunchyrust-floating-close:hover {
                                    border-color: #f47521;
                                    background: #f47521;
                                }
                                .crunchyrust-floating-close:focus-visible {
                                    outline: 2px solid #f47521;
                                    outline-offset: 2px;
                                }
                                .crunchyrust-floating-close svg {
                                    width: 16px;
                                    height: 16px;
                                }
                                @media (prefers-reduced-motion: reduce) {
                                    .crunchyrust-floating-close {
                                        transition: none;
                                    }
                                }
                            `;
                            (document.head || document.documentElement).appendChild(style);
                        }

                        const button = createCloseButton('crunchyrust-floating-close');
                        button.dataset.crunchyrustFloatingClose = 'true';
                        (document.body || document.documentElement).appendChild(button);
                        return true;
                    };

                    // On pages with the standard logo, reveal the close button beside it.
                    const installLogoCloseButton = () => {
                        const logo = document.querySelector('header a.erc-logo');
                        if (!logo) return installFloatingCloseButton();
                        document.querySelector(
                            '[data-crunchyrust-floating-close="true"]'
                        )?.remove();

                        const container = logo.closest('.header-logo') || logo.parentElement;
                        if (!container) return installFloatingCloseButton();

                        const containerWidth = container.getBoundingClientRect().width;
                        if (!containerWidth) return installFloatingCloseButton();

                        const styleId = 'crunchyrust-logo-close-style';
                        if (!document.getElementById(styleId)) {
                            const style = document.createElement('style');
                            style.id = styleId;
                            style.textContent = `
                                [data-crunchyrust-logo-close-container="true"] {
                                    position: relative;
                                    flex: 0 0 var(--crunchyrust-logo-width);
                                    overflow: visible;
                                    transition: flex-basis 240ms cubic-bezier(0.2, 0.8, 0.2, 1);
                                }
                                [data-crunchyrust-logo-close-container="true"]:hover,
                                [data-crunchyrust-logo-close-container="true"]:focus-within {
                                    flex-basis: calc(var(--crunchyrust-logo-width) + 48px);
                                }
                                .crunchyrust-logo-close-logo {
                                    position: relative;
                                    z-index: 1;
                                    transform: translateX(0);
                                    transition: transform 240ms cubic-bezier(0.2, 0.8, 0.2, 1);
                                }
                                [data-crunchyrust-logo-close-container="true"]:hover .crunchyrust-logo-close-logo,
                                [data-crunchyrust-logo-close-container="true"]:focus-within .crunchyrust-logo-close-logo {
                                    transform: translateX(20px);
                                }
                                .crunchyrust-close-app {
                                    position: absolute;
                                    top: 50%;
                                    left: 4px;
                                    z-index: 2;
                                    display: grid;
                                    width: 28px;
                                    height: 28px;
                                    padding: 0;
                                    place-items: center;
                                    transform: translate(-8px, -50%) scale(0.82);
                                    border: 1px solid transparent;
                                    border-radius: 50%;
                                    background: transparent;
                                    color: #f2f2f2;
                                    cursor: pointer;
                                    opacity: 0;
                                    pointer-events: none;
                                    visibility: hidden;
                                    transition:
                                        opacity 180ms ease,
                                        transform 240ms cubic-bezier(0.2, 0.8, 0.2, 1),
                                        visibility 180ms ease,
                                        background-color 180ms ease,
                                        border-color 180ms ease;
                                }
                                [data-crunchyrust-logo-close-container="true"]:hover .crunchyrust-close-app,
                                [data-crunchyrust-logo-close-container="true"]:focus-within .crunchyrust-close-app {
                                    transform: translate(0, -50%) scale(1);
                                    opacity: 1;
                                    pointer-events: auto;
                                    visibility: visible;
                                }
                                .crunchyrust-close-app:hover {
                                    border-color: #f47521;
                                    background: #f47521;
                                }
                                .crunchyrust-close-app:focus-visible {
                                    outline: 2px solid #f47521;
                                    outline-offset: 2px;
                                }
                                .crunchyrust-close-app svg {
                                    width: 16px;
                                    height: 16px;
                                }
                                @media (prefers-reduced-motion: reduce) {
                                    [data-crunchyrust-logo-close-container="true"],
                                    .crunchyrust-logo-close-logo,
                                    .crunchyrust-close-app {
                                        transition: none;
                                    }
                                }
                            `;
                            document.head.appendChild(style);
                        }

                        container.dataset.crunchyrustLogoCloseContainer = 'true';
                        container.style.setProperty('--crunchyrust-logo-width', `${containerWidth}px`);
                        logo.classList.add('crunchyrust-logo-close-logo');

                        let closeButton = container.querySelector(
                            '[data-crunchyrust-close-button="true"]'
                        );
                        if (!closeButton) {
                            closeButton = createCloseButton('crunchyrust-close-app');
                            closeButton.dataset.crunchyrustCloseButton = 'true';
                        }
                        if (closeButton.getAttribute('aria-label') !== tooltipLabels.close) {
                            closeButton.setAttribute('aria-label', tooltipLabels.close);
                        }
                        if (closeButton.title !== tooltipLabels.close) {
                            closeButton.title = tooltipLabels.close;
                        }
                        if (closeButton.nextElementSibling !== logo) {
                            container.insertBefore(closeButton, logo);
                        }
                        return true;
                    };

                    // Add back/forward controls before the first navigation link.
                    const installHistoryButtons = () => {
                        const header = document.querySelector('header a.erc-logo')?.closest('header')
                            || document.querySelector('header');
                        if (!header) return false;

                        const headerNav = header.querySelector('.header-nav')
                            || header.querySelector('nav')
                            || header.querySelector('.header-internal-links')?.parentElement;
                        if (!headerNav) return false;
                        const linksContainer = headerNav.querySelector('.header-internal-links')
                            || headerNav;
                        const firstNavLink = Array.from(
                            linksContainer.querySelectorAll('a, button')
                        ).find((element) =>
                            !element.hasAttribute('data-crunchyrust-history')
                        );
                        if (!firstNavLink) return false;
                        const buttonParent = firstNavLink.parentElement;
                        if (!buttonParent) return false;

                        const styleId = 'crunchyrust-history-buttons-style';
                        if (!document.getElementById(styleId)) {
                            const style = document.createElement('style');
                            style.id = styleId;
                            style.textContent = `
                                .crunchyrust-history-button {
                                    display: inline-flex;
                                    width: 36px;
                                    min-width: 36px;
                                    height: 40px;
                                    align-items: center;
                                    justify-content: center;
                                    align-self: center;
                                    box-sizing: border-box;
                                    padding: 0;
                                    border: 0;
                                    border-radius: 4px;
                                    background: transparent;
                                    color: #f2f2f2;
                                    cursor: pointer;
                                    line-height: 1;
                                    transform: scale(1);
                                    transition:
                                        background-color 160ms ease,
                                        color 160ms ease,
                                        transform 120ms ease-out;
                                }
                                .crunchyrust-history-button:hover {
                                    color: #f47521;
                                }
                                .crunchyrust-history-button:active {
                                    transform: scale(0.92);
                                    background: rgba(244, 117, 33, 0.18);
                                    color: #ff9a50;
                                }
                                .crunchyrust-history-button:focus-visible {
                                    outline: 2px solid #f47521;
                                    outline-offset: -2px;
                                }
                                .crunchyrust-history-button svg {
                                    display: block;
                                    width: 20px;
                                    height: 20px;
                                    transform: scale(1);
                                    transition: transform 180ms cubic-bezier(0.2, 0.8, 0.2, 1);
                                }
                                .crunchyrust-history-button:hover svg {
                                    transform: scale(1.28);
                                }
                                .crunchyrust-history-button:active svg {
                                    transform: scale(0.94);
                                }
                                @media (prefers-reduced-motion: reduce) {
                                    .crunchyrust-history-button,
                                    .crunchyrust-history-button svg {
                                        transition: none;
                                    }
                                }
                            `;
                            document.head.appendChild(style);
                        }

                        const createButton = (direction, label, path) => {
                            const existingButton = headerNav.querySelector(
                                `[data-crunchyrust-history="${direction}"]`
                            );
                            if (existingButton) {
                                if (existingButton.getAttribute('aria-label') !== label) {
                                    existingButton.setAttribute('aria-label', label);
                                }
                                if (existingButton.title !== label) {
                                    existingButton.title = label;
                                }
                                return existingButton;
                            }

                            const button = document.createElement('button');
                            button.type = 'button';
                            button.className = 'crunchyrust-history-button';
                            button.dataset.crunchyrustHistory = direction;
                            button.setAttribute('aria-label', label);
                            button.title = label;
                            button.innerHTML = `
                                <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
                                    <path d="${path}" stroke="currentColor" stroke-width="2"
                                        stroke-linecap="round" stroke-linejoin="round" />
                                </svg>
                            `;
                            button.addEventListener('click', (event) => {
                                event.preventDefault();
                                event.stopPropagation();
                                if (direction === 'back') {
                                    window.history.back();
                                } else {
                                    window.history.forward();
                                }
                            });
                            return button;
                        };

                        const backButton = createButton(
                            'back',
                            tooltipLabels.back,
                            'M15 18l-6-6 6-6'
                        );
                        const forwardButton = createButton(
                            'forward',
                            tooltipLabels.forward,
                            'M9 18l6-6-6-6'
                        );
                        if (
                            backButton.parentElement !== buttonParent ||
                            backButton.nextElementSibling !== forwardButton ||
                            forwardButton.nextElementSibling !== firstNavLink
                        ) {
                            buttonParent.insertBefore(backButton, firstNavLink);
                            buttonParent.insertBefore(forwardButton, firstNavLink);
                        }
                        return true;
                    };

                    // Ignore unrelated DOM activity; re-check when Crunchyroll changes the header.
                    const isHeaderMutation = (mutation) => {
                        const header = document.querySelector('header');
                        if (
                            mutation.target === document.body ||
                            mutation.target === document.documentElement
                        ) {
                            return true;
                        }
                        if (header && (
                            mutation.target === header || header.contains(mutation.target)
                        )) {
                            return true;
                        }
                        return [...mutation.addedNodes, ...mutation.removedNodes].some((node) =>
                            node instanceof Element &&
                            (node.matches('header') || node.querySelector('header'))
                        );
                    };
                    let headerCheckScheduled = false;
                    // Coalesce rapid page mutations into one animation-frame check.
                    const ensureHeaderButtons = () => {
                        if (headerCheckScheduled) return;
                        headerCheckScheduled = true;
                        requestAnimationFrame(() => {
                            headerCheckScheduled = false;
                            installLogoCloseButton();
                            installHistoryButtons();
                        });
                    };

                    ensureHeaderButtons();
                    const headerObserver = new MutationObserver((mutations) => {
                        if (mutations.some(isHeaderMutation)) ensureHeaderButtons();
                    });
                    headerObserver.observe(document.documentElement, {
                        childList: true,
                        subtree: true
                    });

                })();
                "#,
            ) {
                eprintln!("Failed to install the window drag region: {error}");
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running CrunchyRust");
}
