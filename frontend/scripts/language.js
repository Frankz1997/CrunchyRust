(() => {
    if (window.__crunchyrustLanguageTracking) return;
    window.__crunchyrustLanguageTracking = true;

    let savedLanguage;
    // Serialize saves so a quick language switch cannot persist an older preference last.
    let pendingSave = Promise.resolve();
    const updateLanguage = () => {
        const pathLanguage = location.pathname.split('/').filter(Boolean)[0] || '';
        const locale = document.documentElement.lang.trim() ||
            (/^[a-z]{2}(?:[-_][a-z]{2})?$/i.test(pathLanguage) ? pathLanguage : '') ||
            navigator.language || 'en';
        const language = locale.toLowerCase().split(/[-_]/)[0] === 'es' ? 'es' : 'en';
        pendingSave = pendingSave.then(async () => {
            if (language === savedLanguage) return;
            await window.__TAURI__.core.invoke('remember_language', { language });
            savedLanguage = language;
        }).catch(error => console.error('Failed to save the Crunchyroll language:', error));
    };

    new MutationObserver(updateLanguage).observe(document.documentElement, {
        attributes: true, attributeFilter: ['lang'],
    });
    for (const method of ['pushState', 'replaceState']) {
        const original = history[method];
        history[method] = function (...args) {
            const result = original.apply(this, args);
            updateLanguage();
            return result;
        };
    }
    window.addEventListener('popstate', updateLanguage);
    updateLanguage();
})();
