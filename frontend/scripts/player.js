(() => {
    const hostname = location.hostname.toLowerCase();
    if (hostname !== 'crunchyroll.com' && !hostname.endsWith('.crunchyroll.com')) return;

    // Expand the player to the viewport and hide the page header until requested.
    const styleText = stylesheet;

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
            const hidePlayerHeader = () => {
                root.classList.remove('crunchyrust-player-header-visible');
            };

            document.addEventListener('mousemove', (event) => {
                if (!root.classList.contains('crunchyrust-watch-mode')) return;
                const headerHeight = window.__crunchyrustHeader?.height || 0;
                if (!headerHeight) return;
                const headerRevealZone = headerHeight * 4 / 3;
                const headerHideZone = headerHeight * 2;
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
