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
            event.clientY > (window.__crunchyrustHeader?.height || 48) ||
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
        style.textContent = stylesheet;

        const loadingScreen = document.createElement('div');
        loadingScreen.id = 'crunchyrust-startup-loading';
        loadingScreen.setAttribute('role', 'status');
        loadingScreen.setAttribute('aria-live', 'polite');

        const spinner = document.createElement('div');
        spinner.id = 'crunchyrust-startup-loading-spinner';
        spinner.setAttribute('aria-hidden', 'true');
        const label = document.createElement('span');
        loadingScreen.append(spinner, label);

        document.head.appendChild(style);
        document.documentElement.appendChild(loadingScreen);

        const setLanguage = savedLanguage => {
            const locale = savedLanguage || navigator.language || 'en';
            const language = locale.toLowerCase().split(/[-_]/)[0] === 'es' ? 'es' : 'en';
            loadingScreen.lang = language;
            label.textContent = language === 'es' ? 'Cargando Crunchyroll…' : 'Loading Crunchyroll…';
        };
        // Wait for the saved preference before showing text, avoiding a flash in the system language.
        Promise.resolve()
            .then(() => window.__TAURI__.core.invoke('get_saved_language'))
            .then(setLanguage)
            .catch(error => {
                console.error('Failed to read the saved Crunchyroll language:', error);
                setLanguage(null);
            });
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
