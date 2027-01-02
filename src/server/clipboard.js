// Runs only on explicit editor shortcuts. No clipboard permissions or polling.
({op, text, expected, from, to, count}) => {
    if (expected && location.href !== expected) return null;
    // Camoufox CLI only emits clicks. Resolve both endpoints at mouse-up
    // so dragging over links selects their text without following them.
    if (op === 'range') {
        const a = document.caretPositionFromPoint?.(...from);
        const b = document.caretPositionFromPoint?.(...to);
        if (!a || !b) return null;
        const node = a.offsetNode;
        const multi = count > 1 && Math.hypot(from[0]-to[0],from[1]-to[1]) < 7;
        if (node.matches?.('input,textarea')) {
            if (node !== b.offsetNode || node.selectionStart == null) return null;
            node.focus();
            const start = Math.min(a.offset,b.offset), end = Math.max(a.offset,b.offset);
            if (multi) node.select();
            else node.setSelectionRange(start,end,a.offset>b.offset?'backward':'forward');
        } else {
            if (document.activeElement?.matches('input,textarea')) document.activeElement.blur();
            const selection = window.getSelection();
            selection.setBaseAndExtent(node,a.offset,b.offsetNode,b.offset);
            if (multi && node.nodeType === Node.TEXT_NODE) {
                const granularity = count === 2 ? 'word' : 'line';
                selection.modify('move','backward',granularity);
                selection.modify('extend','forward',granularity);
            }
        }
        return null;
    }
    let doc = document, el = doc.activeElement;
    for (let depth = 0; el && depth < 32; depth++) {
        if (el.shadowRoot?.activeElement) el = el.shadowRoot.activeElement;
        else if (el.localName === 'iframe' || el.localName === 'frame') {
            if (!el.contentDocument) return null;
            doc = el.contentDocument;
            el = doc.activeElement;
        } else break;
    }
    if (!el) return null;
    const win = doc.defaultView;
    const field = el.matches('textarea, input') &&
        (el.localName === 'textarea' || /^(text|email|search|password|tel|url|number)$/.test(el.type));
    const editable = field ? !(el.disabled || el.readOnly) :
        el.isContentEditable || doc.designMode === 'on';
    if (op === 'select') {
        if (field) el.select();
        else doc.execCommand('selectAll');
        return null;
    }
    const secret = field && el.type === 'password';
    if (op === 'copy' || op === 'cut') {
        if (secret) return null;
        const selection = field && el.selectionStart != null
            ? el.value.slice(el.selectionStart, el.selectionEnd)
            : win.getSelection()?.toString();
        if (!selection || selection.length > 1024 * 1024) return null;
        if (op === 'cut' && editable) doc.execCommand('delete');
        return selection;
    }
    if (op !== 'paste' || !editable || typeof text !== 'string' || !text) return null;
    // Editors can consume paste themselves. For standard fields the browser
    // handles selection replacement, undo and input events.
    const data = new win.DataTransfer();
    data.setData('text/plain', text);
    const event = new win.ClipboardEvent('paste', {
        clipboardData: data, dataType: 'text/plain', data: text, bubbles: true, cancelable: true, composed: true
    });
    if (el.dispatchEvent(event) && el.matches(':focus')) doc.execCommand('insertText', false, text);
    return null;
}
