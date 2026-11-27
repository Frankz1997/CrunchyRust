const closeButton = document.getElementById('close');
const retryButton = document.getElementById('retry');
const status = document.getElementById('status');
const preferredLanguage = new URLSearchParams(location.search).get('lang') || navigator.language || 'en';
const language = preferredLanguage.toLowerCase().split(/[-_]/)[0] === 'es' ? 'es' : 'en';
const messages = {
    es: {
        title: 'CrunchyRust — No se pudo cargar',
        heading: 'No se pudo cargar Crunchyroll',
        description: 'Comprueba tu conexión a Internet y vuelve a intentarlo. Si tienes conexión, el servicio podría no estar disponible temporalmente.',
        retry: 'Reintentar', close: 'Cerrar CrunchyRust', titlebar: 'Barra de la ventana',
        connecting: 'Conectando con Crunchyroll…',
        closeError: 'No se pudo cerrar la ventana. Puedes usar Alt + F4.',
    },
    en: {
        title: 'CrunchyRust — Unable to load',
        heading: 'Unable to load Crunchyroll',
        description: 'Check your Internet connection and try again. If you are connected, the service may be temporarily unavailable.',
        retry: 'Retry', close: 'Close CrunchyRust', titlebar: 'Window title bar',
        connecting: 'Connecting to Crunchyroll…',
        closeError: 'Unable to close the window. You can use Alt + F4.',
    },
}[language];

document.documentElement.lang = language;
document.title = messages.title;
document.getElementById('heading').textContent = messages.heading;
document.getElementById('description').textContent = messages.description;
document.getElementById('titlebar').setAttribute('aria-label', messages.titlebar);
retryButton.textContent = messages.retry;
closeButton.setAttribute('aria-label', messages.close);
closeButton.title = messages.close;

closeButton.addEventListener('click', async () => {
    try {
        await window.__TAURI__.window.getCurrentWindow().close();
    } catch (error) {
        console.error('Failed to close CrunchyRust:', error);
        status.textContent = messages.closeError;
    }
});

retryButton.addEventListener('click', () => {
    let target = 'https://www.crunchyroll.com/';
    try {
        const url = new URL(new URLSearchParams(location.search).get('retry'));
        if (url.protocol === 'https:' &&
            (url.hostname === 'crunchyroll.com' || url.hostname.endsWith('.crunchyroll.com'))) {
            target = url.href;
        }
    } catch {
        // Invalid or absent retry URLs return to the official home page.
    }
    retryButton.disabled = true;
    status.textContent = messages.connecting;
    location.replace(target);
});
