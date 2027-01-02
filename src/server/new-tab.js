({links, name, title, language, addLabel}) => {
    if (location.href !== 'about:blank' || window.opener || window !== window.top ||
        (document.body.childElementCount && !document.querySelector('main[data-tocanix]'))) return false;
    document.querySelector('main[data-tocanix]')?.remove();
    document.querySelector('style[data-tocanix]')?.remove();
    const add = (parent, tag, text) => {
        const el = document.createElement(tag);
        if (text) el.textContent = text;
        parent.appendChild(el);
        return el;
    };
    document.title = title;
    document.documentElement.lang = language;
    add(document.head, 'style', `
        * { box-sizing: border-box }
        body { margin:0; min-height:100vh; display:grid; place-items:center;
            color:#272342; background:radial-gradient(ellipse at 90% 100%,#ffdfcd,transparent 55%),
            radial-gradient(ellipse at 5% 5%,#dfd6ff,transparent 58%),#f8f7fe;
            font:15px system-ui,sans-serif }
        main { width:min(1040px,96vw); padding:64px 0 12vh; text-align:center }
        header { color:#6b529b; font-size:13px; font-weight:650; letter-spacing:.16em; text-transform:uppercase }
        h1 { font-size:clamp(28px,4vw,44px); margin:10px 0 38px; letter-spacing:-.04em }
        nav { display:flex; flex-wrap:wrap; justify-content:center; gap:8px }
        button { font:inherit; border:0; background:none; cursor:pointer }
        a, button { width:138px; padding:18px 4px; border-radius:20px; color:inherit; text-decoration:none;
            transition:background .18s, transform .18s; overflow-wrap:anywhere; font-size:14px; font-weight:500 }
        button:hover, button:focus-visible, a:hover, a:focus-visible { background:#ffffff90; transform:translateY(-3px) }
        span { display:grid; place-items:center; margin:0 auto 13px; border-radius:50%; width:62px; height:62px;
            font-weight:700; font-size:23px; color:#7656b4; background:white; box-shadow:0 5px 16px #27184712 }
        button span { font: 34px system-ui; background:#f1ebff; border:1px dashed #997bcf }
        img { width:30px; height:30px; object-fit:contain }
        @media(prefers-color-scheme:dark) {
            body { color:#faf8ff; background:radial-gradient(ellipse at 25% 0,#382f55,transparent 65%),#1b1928 }
            header { color:#c9b1ff } button:hover, button:focus-visible, a:hover, a:focus-visible { background:#ffffff12 }
        }
    `).dataset.tocanix = "";
    const main = add(document.body, 'main');
    main.dataset.tocanix = '';
    add(main, 'header', 'Tocanix');
    add(main, 'h1', name);
    const nav = add(main, 'nav');
    for (const {title, url, icon} of links) {
        const link = add(nav, 'a');
        link.href = url;
        link.rel = 'noreferrer';
        link.title = new URL(url).host;
        const circle = add(link, 'span');
        circle.setAttribute('aria-hidden', 'true');
        const fallback = () => { circle.textContent = title.trim()[0].toUpperCase(); };
        if (icon) {
            const img = add(circle, 'img');
            img.alt = '';
            img.onerror = fallback;
            img.src = 'data:image/png;base64,' + icon;
        } else fallback();
        link.appendChild(document.createTextNode(title));
    }
    const button = add(nav, 'button');
    add(button, 'span', '+').setAttribute('aria-hidden', 'true');
    button.appendChild(document.createTextNode(addLabel));
    button.onclick = () => { document.title = addLabel; };
    return true;
}
