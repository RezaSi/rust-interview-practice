// Shared helpers for the Rust Interview Practice web UI.
'use strict';

// The data a page's server-side template left for its script.
function readPageData() {
    const element = document.getElementById('page-data');
    if (!element) return {};
    try {
        return JSON.parse(element.textContent);
    } catch (error) {
        console.error('Could not read the page data:', error);
        return {};
    }
}

// Escapes text for use inside HTML, attribute values included.
function escapeHtml(text) {
    return String(text == null ? '' : text)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#039;');
}

// GitHub usernames: letters, digits and single hyphens, not at either end.
function isValidUsername(name) {
    return typeof name === 'string' && /^[A-Za-z0-9](?:[A-Za-z0-9]|-(?=[A-Za-z0-9])){0,38}$/.test(name);
}

function formatDate(dateString) {
    const date = new Date(dateString);
    if (Number.isNaN(date.getTime())) return '';
    return date.toLocaleDateString('en-US', { year: 'numeric', month: 'short', day: 'numeric' });
}

function formatTime(dateString) {
    const date = new Date(dateString);
    if (Number.isNaN(date.getTime())) return '';
    return date.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', timeZoneName: 'short' });
}

function formatExecutionTime(ms) {
    if (ms < 1000) return ms + 'ms';
    return (ms / 1000).toFixed(2) + 's';
}

// Colors cargo test output: passing and failing tests, the summary line,
// and compiler errors and warnings. Returns HTML.
function formatTestOutput(output) {
    return String(output || '').split('\n').map(line => {
        const safe = escapeHtml(line);
        if (/^test .* \.\.\. ok$/.test(line) || /^test result: ok\./.test(line)) {
            return `<span class="text-success">${safe}</span>`;
        }
        if (/^test .* \.\.\. FAILED$/.test(line) || /^test result: FAILED/.test(line) || /^error(\[E\d+\])?:/.test(line)) {
            return `<span class="text-danger">${safe}</span>`;
        }
        if (/^warning:/.test(line)) {
            return `<span class="text-warning">${safe}</span>`;
        }
        return safe;
    }).join('\n');
}

// Syntax highlighting for code blocks that haven't been highlighted yet.
function highlightCode(root) {
    if (typeof hljs === 'undefined') return;
    (root || document).querySelectorAll('pre code').forEach(element => {
        if (!element.dataset.highlighted) hljs.highlightElement(element);
    });
}

// Markdown from the AI, rendered with marked. Raw HTML in the answer is shown
// as text, links only work for http(s), and images aren't loaded.
function renderAiMarkdown(text) {
    const source = String(text == null ? '' : text);
    if (typeof marked === 'undefined') {
        return escapeHtml(source).replace(/\n/g, '<br>');
    }
    const renderer = new marked.Renderer();
    renderer.html = html => escapeHtml(html);
    renderer.image = (href, title, alt) => escapeHtml(alt || '');
    renderer.link = (href, title, linkText) => {
        if (!/^https?:\/\//i.test(href || '')) return linkText;
        return `<a href="${escapeHtml(href)}" target="_blank" rel="noopener noreferrer">${linkText}</a>`;
    };
    try {
        return marked.parse(source, { renderer, gfm: true, breaks: true, headerIds: false, mangle: false });
    } catch (error) {
        return escapeHtml(source).replace(/\n/g, '<br>');
    }
}

// An Ace editor for Rust code.
function createEditor(elementId, code, isReadOnly) {
    const editor = ace.edit(elementId);
    editor.setTheme('ace/theme/chrome');
    editor.session.setMode('ace/mode/rust');
    editor.session.setTabSize(4);
    editor.session.setUseSoftTabs(true);
    editor.setOptions({
        fontSize: '14px',
        showPrintMargin: false,
        showGutter: true,
        highlightActiveLine: !isReadOnly,
        wrap: true,
    });
    editor.setReadOnly(!!isReadOnly);
    editor.setValue(code || '', -1);
    return editor;
}

// The toast at the bottom right of the challenge pages.
function showToast(title, message, type) {
    const toastElement = document.getElementById('statusToast');
    if (!toastElement) return;
    document.getElementById('toast-title').textContent = title;
    document.getElementById('toast-message').textContent = message;
    toastElement.className = 'toast';
    if (type === 'success') {
        toastElement.classList.add('bg-success', 'text-white');
    } else if (type === 'error' || type === 'danger') {
        toastElement.classList.add('bg-danger', 'text-white');
    } else if (type === 'warning') {
        toastElement.classList.add('bg-warning');
    } else {
        toastElement.classList.add('bg-info', 'text-white');
    }
    bootstrap.Toast.getOrCreateInstance(toastElement, { delay: 5000 }).show();
}

// Copies text, falling back to a hidden text area where the Clipboard API
// isn't available.
function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
        return navigator.clipboard.writeText(text);
    }
    return new Promise((resolve, reject) => {
        const area = document.createElement('textarea');
        area.value = text;
        area.setAttribute('readonly', '');
        area.style.position = 'fixed';
        area.style.opacity = '0';
        document.body.appendChild(area);
        area.select();
        const copied = document.execCommand('copy');
        document.body.removeChild(area);
        if (copied) resolve(); else reject(new Error('copy failed'));
    });
}

// Highlighting in the learning material, saved in this browser.
class LearningHighlighter {
    constructor(containerId, storageId) {
        this.container = document.getElementById(containerId);
        this.storageId = storageId;
        this.storageKey = `highlights_challenge_${storageId}`;
        this.isHighlighting = false;
        this.highlightColor = '#ffeb3b';
        this.highlights = this.loadHighlights();
        if (!this.container) return;
        this.addControls();
        this.applyHighlights();
        this.addEventListeners();
    }

    addControls() {
        const controls = document.createElement('div');
        controls.className = 'highlighting-controls mb-3 p-2 bg-light rounded border';
        controls.innerHTML = `
            <div class="d-flex align-items-center justify-content-between flex-wrap gap-2">
                <div class="d-flex align-items-center gap-2">
                    <span class="fw-semibold text-muted small">Highlights:</span>
                    <button class="btn btn-sm btn-outline-primary" id="toggle-highlight-btn">
                        <i class="bi bi-highlighter"></i> Toggle
                    </button>
                    <div class="d-flex align-items-center gap-1">
                        <span class="text-muted small">Color:</span>
                        <div class="color-options">
                            <button class="color-btn active" data-color="#ffeb3b" style="background-color: #ffeb3b;" title="Yellow" aria-label="Yellow"></button>
                            <button class="color-btn" data-color="#ffcdd2" style="background-color: #ffcdd2;" title="Pink" aria-label="Pink"></button>
                            <button class="color-btn" data-color="#c8e6c9" style="background-color: #c8e6c9;" title="Green" aria-label="Green"></button>
                            <button class="color-btn" data-color="#bbdefb" style="background-color: #bbdefb;" title="Blue" aria-label="Blue"></button>
                        </div>
                    </div>
                </div>
                <div class="d-flex align-items-center gap-1">
                    <button class="btn btn-sm btn-outline-secondary" id="clear-highlights-btn" title="Clear all highlights" aria-label="Clear all highlights">
                        <i class="bi bi-trash"></i>
                    </button>
                    <button class="btn btn-sm btn-outline-info" id="export-highlights-btn" title="Export highlights" aria-label="Export highlights">
                        <i class="bi bi-download"></i>
                    </button>
                </div>
            </div>
            <div class="mt-2 d-flex justify-content-between align-items-center">
                <small class="text-muted"><span id="highlight-status">Mode: OFF</span></small>
                <small class="text-muted"><span id="highlight-count"></span></small>
            </div>`;
        this.container.insertBefore(controls, this.container.firstChild);
        this.updateHighlightCount();
    }

    addEventListeners() {
        document.getElementById('toggle-highlight-btn').addEventListener('click', () => this.toggleHighlightMode());
        const colorButtons = this.container.querySelectorAll('.color-btn');
        colorButtons.forEach(button => {
            button.addEventListener('click', event => {
                colorButtons.forEach(other => other.classList.remove('active'));
                event.currentTarget.classList.add('active');
                this.highlightColor = event.currentTarget.dataset.color;
            });
        });
        document.getElementById('clear-highlights-btn').addEventListener('click', () => this.clearAllHighlights());
        document.getElementById('export-highlights-btn').addEventListener('click', () => this.exportHighlights());
        this.container.addEventListener('mouseup', () => this.handleMouseUp());
    }

    toggleHighlightMode() {
        this.isHighlighting = !this.isHighlighting;
        const toggle = document.getElementById('toggle-highlight-btn');
        const status = document.getElementById('highlight-status');
        toggle.classList.toggle('btn-primary', this.isHighlighting);
        toggle.classList.toggle('btn-outline-primary', !this.isHighlighting);
        toggle.innerHTML = this.isHighlighting
            ? '<i class="bi bi-highlighter"></i> ON'
            : '<i class="bi bi-highlighter"></i> Toggle';
        status.textContent = this.isHighlighting ? 'Mode: ON - Click & drag to highlight' : 'Mode: OFF';
        this.container.style.cursor = this.isHighlighting ? 'crosshair' : 'default';
    }

    handleMouseUp() {
        if (!this.isHighlighting) return;
        const selection = window.getSelection();
        if (selection.rangeCount && selection.toString().trim()) {
            this.highlightSelection(selection);
        }
    }

    makeHighlight(color) {
        const span = document.createElement('span');
        span.className = 'highlighted-text';
        span.style.backgroundColor = color;
        span.title = 'Click × to remove highlight';
        const remove = document.createElement('span');
        remove.className = 'highlight-delete-btn';
        remove.textContent = '×';
        remove.title = 'Remove highlight';
        remove.addEventListener('click', event => {
            event.stopPropagation();
            this.removeHighlight(span);
        });
        return { span, remove };
    }

    highlightSelection(selection) {
        const range = selection.getRangeAt(0);
        if (!this.container.contains(range.commonAncestorContainer)) return;
        const text = selection.toString().trim();
        if (!text) return;
        const { span, remove } = this.makeHighlight(this.highlightColor);
        span.appendChild(range.extractContents());
        span.appendChild(remove);
        range.insertNode(span);
        this.highlights.push({
            id: Date.now() + Math.random(),
            text,
            color: this.highlightColor,
            timestamp: new Date().toISOString(),
        });
        this.saveHighlights();
        this.updateHighlightCount();
        selection.removeAllRanges();
    }

    removeHighlight(element) {
        const remove = element.querySelector('.highlight-delete-btn');
        if (remove) remove.remove();
        const text = element.textContent;
        this.highlights = this.highlights.filter(highlight => highlight.text !== text.trim());
        this.saveHighlights();
        this.updateHighlightCount();
        const parent = element.parentNode;
        while (element.firstChild) parent.insertBefore(element.firstChild, element);
        parent.removeChild(element);
        parent.normalize();
    }

    applyHighlights() {
        this.highlights.forEach(highlight => this.applyHighlight(highlight));
    }

    // Wraps the first occurrence of the saved text that sits in a single text
    // node; text that spanned several elements can't be restored this way.
    applyHighlight(highlight) {
        const walker = document.createTreeWalker(this.container, NodeFilter.SHOW_TEXT);
        let node;
        while ((node = walker.nextNode())) {
            if (node.parentElement && node.parentElement.closest('.highlighting-controls, .highlighted-text')) continue;
            const index = node.textContent.indexOf(highlight.text);
            if (index === -1) continue;
            const range = document.createRange();
            range.setStart(node, index);
            range.setEnd(node, index + highlight.text.length);
            const { span, remove } = this.makeHighlight(highlight.color);
            span.appendChild(range.extractContents());
            span.appendChild(remove);
            range.insertNode(span);
            return;
        }
    }

    clearAllHighlights() {
        if (!confirm('Are you sure you want to clear all highlights?')) return;
        this.container.querySelectorAll('.highlighted-text').forEach(element => this.removeHighlight(element));
        this.highlights = [];
        this.saveHighlights();
        this.updateHighlightCount();
    }

    exportHighlights() {
        if (this.highlights.length === 0) {
            alert('No highlights to export');
            return;
        }
        const data = {
            challenge: this.storageId,
            exportDate: new Date().toISOString(),
            highlights: this.highlights,
        };
        const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
        const url = URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = url;
        link.download = `highlights_challenge_${this.storageId}.json`;
        document.body.appendChild(link);
        link.click();
        document.body.removeChild(link);
        URL.revokeObjectURL(url);
    }

    loadHighlights() {
        try {
            const saved = JSON.parse(localStorage.getItem(this.storageKey) || '[]');
            return Array.isArray(saved) ? saved : [];
        } catch (error) {
            return [];
        }
    }

    saveHighlights() {
        try {
            localStorage.setItem(this.storageKey, JSON.stringify(this.highlights));
        } catch (error) {
            console.error('Could not save highlights:', error);
        }
    }

    updateHighlightCount() {
        const count = document.getElementById('highlight-count');
        if (count) count.textContent = `${this.highlights.length} highlights saved`;
    }
}

document.addEventListener('DOMContentLoaded', () => {
    document.querySelectorAll('[data-bs-toggle="tooltip"]').forEach(element => {
        bootstrap.Tooltip.getOrCreateInstance(element);
    });
    highlightCode(document);
});
