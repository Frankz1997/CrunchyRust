(() => {
    if (window.__crunchyrustWindowControls) return;
    window.__crunchyrustWindowControls = true;
    if (!document.getElementById('crunchyrust-window-controls-style')) {
        const style = document.createElement('style');
        style.id = 'crunchyrust-window-controls-style';
        style.textContent = stylesheet;
        document.head.appendChild(style);
    }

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
    // Suppress the WebView's default right-click context menu.
    document.addEventListener('contextmenu', (event) => {
        event.preventDefault();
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

        const button = createCloseButton('crunchyrust-floating-close');
        button.dataset.crunchyrustFloatingClose = 'true';
        (document.body || document.documentElement).appendChild(button);
        return true;
    };

    let observedLogo;
    let observedCloseButton;
    let layoutDirty = true;
    const closeLayoutObserver = new ResizeObserver(() => {
        layoutDirty = true;
        ensureHeaderButtons();
    });

    // On pages with the standard logo, reveal the close button beside it.
    const installLogoCloseButton = () => {
        const logo = document.querySelector('header a.erc-logo');
        if (!logo) {
            closeLayoutObserver.disconnect();
            observedLogo = observedCloseButton = undefined;
            return installFloatingCloseButton();
        }
        document.querySelector(
            '[data-crunchyrust-floating-close="true"]'
        )?.remove();

        const container = logo.closest('.header-logo') || logo.parentElement;
        if (!container) return installFloatingCloseButton();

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
        const layoutChanged = logo !== observedLogo || closeButton !== observedCloseButton;
        if (layoutDirty || layoutChanged) {
            // Measure the logo itself; its container expands during hover.
            const containerStyle = getComputedStyle(container);
            const width = logo.getBoundingClientRect().width +
                (parseFloat(containerStyle.paddingLeft) || 0) +
                (parseFloat(containerStyle.paddingRight) || 0);
            if (!width) return installFloatingCloseButton();
            const closeWidth = `${closeButton.offsetWidth}px`;
            if (container.dataset.crunchyrustLogoCloseContainer !== 'true') {
                container.dataset.crunchyrustLogoCloseContainer = 'true';
            }
            if (!logo.classList.contains('crunchyrust-logo-close-logo')) {
                logo.classList.add('crunchyrust-logo-close-logo');
            }
            for (const [name, value] of [
                ['--crunchyrust-logo-width', `${width}px`],
                ['--crunchyrust-close-width', closeWidth],
            ]) {
                if (container.style.getPropertyValue(name) !== value) container.style.setProperty(name, value);
            }
            layoutDirty = false;
        }
        if (layoutChanged) {
            closeLayoutObserver.disconnect();
            closeLayoutObserver.observe(logo);
            closeLayoutObserver.observe(closeButton);
            observedLogo = logo;
            observedCloseButton = closeButton;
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

    window.__crunchyrustHeader?.onChange(ensureHeaderButtons);
    ensureHeaderButtons();

})();
