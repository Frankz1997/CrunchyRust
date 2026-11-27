(() => {
    const hostname = location.hostname.toLowerCase();
    if (hostname !== 'crunchyroll.com' && !hostname.endsWith('.crunchyroll.com')) return;
    if (window.__crunchyrustHeader) return;

    let header;
    let outerHeader;
    let height = 0;
    const listeners = new Set();
    window.__crunchyrustHeader = {
        get height() { return height; },
        onChange(callback) { listeners.add(callback); },
    };

    const measure = () => {
        // Translations do not change height, so a hidden player header remains measurable.
        const nextHeight = header?.isConnected ? header.getBoundingClientRect().height : 0;
        if (nextHeight === height) return;
        height = nextHeight;
        document.documentElement?.style.setProperty('--crunchyrust-header-height', `${height}px`);
    };
    const resizeObserver = new ResizeObserver(measure);
    let scheduled = false;
    const schedule = () => {
        if (scheduled) return;
        scheduled = true;
        requestAnimationFrame(() => {
            scheduled = false;
            bindHeader();
        });
    };
    const headerObserver = new MutationObserver(schedule);
    const structureObserver = new MutationObserver(() => {
        if (!outerHeader?.isConnected) schedule();
    });
    const bindHeader = () => {
        const nextOuter = document.querySelector('header');
        if (nextOuter !== outerHeader) {
            headerObserver.disconnect();
            structureObserver.disconnect();
            outerHeader = nextOuter;
            if (outerHeader) {
                headerObserver.observe(outerHeader, { childList: true, subtree: true });
                // Ancestor child lists detect replacement without observing the catalog subtree.
                for (let parent = outerHeader.parentNode; parent; parent = parent.parentNode) {
                    structureObserver.observe(parent, { childList: true });
                }
            } else {
                structureObserver.observe(document, { childList: true, subtree: true });
            }
        }
        const nextHeader = outerHeader?.querySelector('.header-content') || outerHeader;
        if (nextHeader !== header) {
            resizeObserver.disconnect();
            header?.removeAttribute('data-crunchyrust-drag-header');
            header = nextHeader;
            header?.setAttribute('data-crunchyrust-drag-header', 'true');
            if (header) resizeObserver.observe(header);
            measure();
        }
        for (const callback of listeners) callback();
    };

    bindHeader();
})();
