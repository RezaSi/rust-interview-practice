// A challenge's page, classic or crate track: the editor, running the tests,
// submitting, hints, learning material and the scoreboard tab.
'use strict';

document.addEventListener('DOMContentLoaded', () => {
    const page = readPageData();
    const isCrate = page.kind === 'crate';
    const draftKey = `${page.storageKey}_code`;

    // What the editor starts from, and what Reset goes back to: your saved
    // solution if you have one, otherwise the starter code.
    const baseline = page.existingSolution || page.starterCode;

    const editor = createEditor('editor', baseline, false);
    const testEditor = createEditor('test-editor', page.testCode, true);
    let isBaseline = true;
    // True while the page itself replaces the code, which isn't an edit.
    let replacing = false;

    function replaceCode(code) {
        replacing = true;
        editor.setValue(code, -1);
        replacing = false;
    }

    // Unsaved work in this browser wins over the saved file: it's newer.
    const draft = localStorage.getItem(draftKey);
    if (draft !== null && draft !== baseline) {
        replaceCode(draft);
        isBaseline = false;
        showSaveIndicator();
    }

    let saveTimeout;
    editor.session.on('change', () => {
        if (replacing) return;
        clearTimeout(saveTimeout);
        isBaseline = false;
        showSavingIndicator();
        saveTimeout = setTimeout(() => {
            localStorage.setItem(draftKey, editor.getValue());
            showSaveIndicator();
        }, 1000);
    });

    editor.selection.on('changeCursor', updateEditorPosition);
    updateEditorPosition();

    // Editors in hidden tabs have no size until the tab is shown.
    document.getElementById('solution-tab').addEventListener('shown.bs.tab', () => editor.resize());
    document.getElementById('tests-tab').addEventListener('shown.bs.tab', () => testEditor.resize());

    // Ctrl/Cmd+Enter runs the tests.
    editor.commands.addCommand({
        name: 'runTests',
        bindKey: { win: 'Ctrl-Enter', mac: 'Command-Enter' },
        exec: () => runTests(false),
    });

    function showSavingIndicator() {
        document.getElementById('saving-indicator').classList.remove('d-none');
        document.getElementById('save-indicator').classList.add('d-none');
    }

    function showSaveIndicator() {
        document.getElementById('saving-indicator').classList.add('d-none');
        document.getElementById('save-indicator').classList.remove('d-none');
        setTimeout(() => {
            if (!isBaseline) document.getElementById('save-indicator').classList.add('d-none');
        }, 2000);
    }

    function hideSaveIndicators() {
        document.getElementById('saving-indicator').classList.add('d-none');
        document.getElementById('save-indicator').classList.add('d-none');
    }

    function updateEditorPosition() {
        const cursor = editor.getCursorPosition();
        document.getElementById('line-number').textContent = cursor.row + 1;
        document.getElementById('col-number').textContent = cursor.column + 1;
    }

    // Reset
    const resetModalElement = document.getElementById('resetModal');
    document.getElementById('reset-editor-btn').addEventListener('click', () => {
        document.getElementById('template-preview-label').textContent = page.existingSolution
            ? 'Your saved solution:'
            : 'Original template preview:';
        document.getElementById('template-preview').textContent =
            baseline.substring(0, 200) + (baseline.length > 200 ? '...' : '');
        bootstrap.Modal.getOrCreateInstance(resetModalElement).show();
    });

    document.getElementById('confirmResetBtn').addEventListener('click', function () {
        const resetButton = document.getElementById('reset-editor-btn');
        const confirmButton = this;
        document.getElementById('reset-icon').classList.add('d-none');
        document.getElementById('reset-spinner').classList.remove('d-none');
        document.getElementById('confirm-reset-text').classList.add('d-none');
        document.getElementById('confirm-reset-spinner').classList.remove('d-none');
        resetButton.disabled = true;
        confirmButton.disabled = true;
        setTimeout(() => {
            clearTimeout(saveTimeout);
            localStorage.removeItem(draftKey);
            replaceCode(baseline);
            isBaseline = true;
            hideSaveIndicators();
            bootstrap.Modal.getOrCreateInstance(resetModalElement).hide();
            document.getElementById('reset-icon').classList.remove('d-none');
            document.getElementById('reset-spinner').classList.add('d-none');
            document.getElementById('confirm-reset-text').classList.remove('d-none');
            document.getElementById('confirm-reset-spinner').classList.add('d-none');
            resetButton.disabled = false;
            confirmButton.disabled = false;
            setTimeout(() => showToast('Success', 'Code successfully reset to original template', 'success'), 200);
        }, 800);
    });

    // Fullscreen
    const wrapper = document.querySelector('.editor-wrapper');
    const fullscreenButton = document.getElementById('fullscreen-btn');

    function setFullscreenTooltip(title) {
        const tooltip = bootstrap.Tooltip.getInstance(fullscreenButton);
        if (tooltip) tooltip.dispose();
        fullscreenButton.setAttribute('title', title);
        new bootstrap.Tooltip(fullscreenButton, { title, placement: 'top' });
    }

    function handleEscapeKey(event) {
        if (event.key === 'Escape') exitFullscreen();
    }

    function exitFullscreen() {
        wrapper.classList.remove('editor-fullscreen');
        fullscreenButton.querySelector('i').className = 'bi bi-arrows-fullscreen';
        setFullscreenTooltip('Enter fullscreen mode (ESC to exit)');
        setTimeout(() => {
            editor.resize();
            updateEditorPosition();
        }, 100);
        document.removeEventListener('keydown', handleEscapeKey);
    }

    fullscreenButton.addEventListener('click', () => {
        if (wrapper.classList.contains('editor-fullscreen')) {
            exitFullscreen();
            return;
        }
        wrapper.classList.add('editor-fullscreen');
        fullscreenButton.querySelector('i').className = 'bi bi-fullscreen-exit';
        setFullscreenTooltip('Exit fullscreen mode (ESC)');
        setTimeout(() => {
            editor.resize();
            updateEditorPosition();
        }, 100);
        document.addEventListener('keydown', handleEscapeKey);
    });

    // Learning material and hints
    new LearningHighlighter('learning-materials', isCrate ? `${page.crate}_${page.slug}` : String(page.number));
    initializeHints();

    // Running and submitting
    const runButton = document.getElementById('run-button');
    const submitButton = document.getElementById('submit-button');
    const results = document.getElementById('test-results');

    function setBusy(button, busy, idleText) {
        const isRun = button === runButton;
        document.getElementById(isRun ? 'run-spinner' : 'submit-spinner').classList.toggle('d-none', !busy);
        document.getElementById(isRun ? 'run-text' : 'submit-text').textContent =
            busy ? (isRun ? 'Running...' : 'Submitting...') : idleText;
        runButton.disabled = busy;
        submitButton.disabled = busy;
    }

    async function postJson(url, body) {
        const response = await fetch(url, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(body),
        });
        const data = await response.json().catch(() => ({}));
        if (!response.ok) throw new Error(data.error || `the server answered ${response.status}`);
        return data;
    }

    function runRequest(submit, username) {
        const code = editor.getValue();
        if (isCrate) {
            return postJson(`/api/crates/${encodeURIComponent(page.crate)}/${encodeURIComponent(page.slug)}/${submit ? 'submit' : 'test'}`,
                { code, username });
        }
        return submit
            ? postJson('/api/submissions', { username, challengeId: page.number, code })
            : postJson('/api/run', { challengeId: page.number, code });
    }

    async function runTests(submit) {
        if (runButton.disabled) return;
        const username = window.currentUsername ? window.currentUsername() : '';
        if (submit && !isValidUsername(username)) {
            showToast('Error', 'Please enter your GitHub username before submitting.', 'error');
            document.getElementById('username').focus();
            return;
        }
        const button = submit ? submitButton : runButton;
        setBusy(button, true);
        bootstrap.Tab.getOrCreateInstance(document.getElementById('results-tab')).show();
        results.innerHTML = `
            <div class="d-flex justify-content-center">
                <div class="spinner-border text-primary" role="status">
                    <span class="visually-hidden">Loading...</span>
                </div>
            </div>
            <p class="text-center mt-2">Running tests... The first run of a challenge compiles its dependencies, which can take a minute.</p>`;
        try {
            const data = await runRequest(submit, username);
            results.innerHTML = resultHtml(data, submit, username);
            if (submit && data.passed) wireSubmissionButtons(username);
            if (data.passed) {
                showToast('Success', submit ? 'Your solution was submitted successfully and all tests passed!' : 'All tests passed!', 'success');
            } else if (!data.compiled && !data.timedOut) {
                showToast('Compile Error', 'Your code didn\'t compile. Check the results tab.', 'error');
            } else {
                showToast('Tests Failed', 'Some tests didn\'t pass. Check the results tab.', 'warning');
            }
        } catch (error) {
            results.innerHTML = `
                <div class="alert alert-danger">
                    <h4 class="alert-heading">Error</h4>
                    <p class="mb-0">${escapeHtml(error.message)}</p>
                </div>`;
            showToast('Error', 'Failed to run tests: ' + error.message, 'error');
        } finally {
            setBusy(runButton, false, 'Run Tests');
            setBusy(submitButton, false, 'Submit Solution');
        }
    }

    runButton.addEventListener('click', () => runTests(false));
    submitButton.addEventListener('click', () => runTests(true));

    function testListHtml(tests) {
        if (!tests || !tests.length) return '';
        const rows = tests.map(test => `
            <li class="list-group-item d-flex align-items-center py-1 small">
                <i class="bi ${test.passed ? 'bi-check-circle-fill text-success' : 'bi-x-circle-fill text-danger'} me-2"></i>
                <code class="text-body">${escapeHtml(test.name)}</code>
            </li>`).join('');
        return `<ul class="list-group mb-3">${rows}</ul>`;
    }

    function commitPath(username) {
        return `${page.path}/submissions/${username}/solution.rs`;
    }

    function commitMessage(username) {
        return isCrate
            ? `Add solution for ${page.crate} ${page.slug} by ${username}`
            : `Add solution for Challenge ${page.number} by ${username}`;
    }

    function gitCommands(username) {
        return [
            `git add ${commitPath(username)}`,
            `git commit -m "${commitMessage(username)}"`,
            'git push origin main',
        ];
    }

    function resultHtml(data, submitted, username) {
        const time = formatExecutionTime(data.executionMs || 0);
        let html = '';
        if (data.passed && submitted) {
            html += `
                <div class="alert alert-success mb-3">
                    <h4 class="alert-heading">Solution Submitted Successfully! 🎉</h4>
                    <p>All ${data.testsTotal} tests passed. Execution time: ${time}</p>
                    <hr>
                    <p class="mb-0">Follow the instructions below to submit your solution to the public scoreboard.</p>
                </div>
                <div class="alert alert-light border-0 py-2 px-3 mb-3 sponsor-cta">
                    <div class="d-flex align-items-center justify-content-between">
                        <div class="d-flex align-items-center">
                            <i class="bi bi-heart text-danger me-2"></i>
                            <small class="text-muted mb-0">
                                <strong>Learned something new?</strong><br>
                                Show some love and help us build more ❤️
                            </small>
                        </div>
                        <div class="d-flex gap-2">
                            <a href="https://github.com/RezaSi/rust-interview-practice" class="btn btn-sm btn-outline-secondary d-flex align-items-center sponsor-cta-button" target="_blank" rel="noopener">
                                <i class="bi bi-star me-1"></i>Star
                            </a>
                            <a href="https://github.com/sponsors/RezaSi" class="btn btn-sm btn-outline-primary d-flex align-items-center sponsor-cta-button" target="_blank" rel="noopener">
                                <i class="bi bi-heart-fill me-1"></i>Sponsor
                            </a>
                        </div>
                    </div>
                </div>
                ${nextStepsHtml(username)}`;
        } else if (data.passed) {
            html += `
                <div class="alert alert-success mb-3">
                    <h4 class="alert-heading">All Tests Passed! 🎉</h4>
                    <p class="mb-0">${data.testsPassed} of ${data.testsTotal} tests passed. Execution time: ${time}</p>
                </div>`;
        } else if (data.timedOut) {
            html += `
                <div class="alert alert-warning mb-3">
                    <h4 class="alert-heading">Tests Timed Out</h4>
                    <p class="mb-0">The tests were stopped before they finished. Look for a loop that never ends, or a lock that's never released.</p>
                </div>`;
        } else if (!data.compiled) {
            html += `
                <div class="alert alert-danger mb-3">
                    <h4 class="alert-heading">Your Code Didn't Compile</h4>
                    <p class="mb-0">Read the compiler's errors below; <code>rustc --explain</code> followed by an error code, like <code>E0382</code>, gives the long version.</p>
                </div>`;
        } else {
            html += `
                <div class="alert alert-danger mb-3">
                    <h4 class="alert-heading">Tests Failed</h4>
                    <p class="mb-0">${data.testsPassed} of ${data.testsTotal} tests passed. Review the output below to fix your solution.</p>
                </div>`;
        }
        html += testListHtml(data.tests);
        html += `
            <div class="card">
                <div class="card-header">Test Output</div>
                <div class="card-body">
                    <pre class="mb-0 test-output"><code>${formatTestOutput(data.output)}</code></pre>
                </div>
            </div>`;
        return html;
    }

    function nextStepsHtml(username) {
        const commands = gitCommands(username).map(command => '$ ' + command).join('\n');
        const fork = `https://github.com/${encodeURIComponent(username)}/rust-interview-practice`;
        return `
            <div class="alert alert-info mb-3">
                <h5>🚀 Next Steps: Create a Pull Request</h5>
                <p class="mb-3">To contribute your solution to the project and appear on the public scoreboard, follow these steps:</p>

                <div class="d-flex gap-2 mb-3 flex-wrap" id="submission-actions">
                    <button class="btn btn-primary" id="save-filesystem-btn">💾 Save to Filesystem</button>
                    <button class="btn btn-secondary" id="copy-commands-btn">📋 Copy Git Commands</button>
                </div>

                <div class="accordion" id="submissionAccordion">
                    <div class="accordion-item">
                        <h2 class="accordion-header">
                            <button class="accordion-button" type="button" data-bs-toggle="collapse" data-bs-target="#step1" aria-expanded="true">
                                <strong>Step 1: Save Your Solution Locally</strong>
                            </button>
                        </h2>
                        <div id="step1" class="accordion-collapse collapse show" data-bs-parent="#submissionAccordion">
                            <div class="accordion-body">
                                <p class="mb-0">Click "💾 Save to Filesystem" above to save your solution to <code>${escapeHtml(commitPath(username))}</code>.</p>
                            </div>
                        </div>
                    </div>

                    <div class="accordion-item">
                        <h2 class="accordion-header">
                            <button class="accordion-button collapsed" type="button" data-bs-toggle="collapse" data-bs-target="#step2">
                                <strong>Step 2: Commit and Push to Your Fork</strong>
                            </button>
                        </h2>
                        <div id="step2" class="accordion-collapse collapse" data-bs-parent="#submissionAccordion">
                            <div class="accordion-body">
                                <p>Run these Git commands from the repository's root folder:</p>
                                <div class="bg-dark text-light p-3 rounded">
                                    <pre class="mb-0 text-light"><code>${escapeHtml(commands)}</code></pre>
                                </div>
                            </div>
                        </div>
                    </div>

                    <div class="accordion-item">
                        <h2 class="accordion-header">
                            <button class="accordion-button collapsed" type="button" data-bs-toggle="collapse" data-bs-target="#step3">
                                <strong>Step 3: Create Pull Request on GitHub</strong>
                            </button>
                        </h2>
                        <div id="step3" class="accordion-collapse collapse" data-bs-parent="#submissionAccordion">
                            <div class="accordion-body">
                                <ol>
                                    <li>Go to your fork on GitHub: <code>${escapeHtml(fork)}</code></li>
                                    <li>You should see a banner saying "This branch is X commits ahead of RezaSi:main"</li>
                                    <li>Click the <strong>"Contribute"</strong> button next to it</li>
                                    <li>Click <strong>"Open pull request"</strong></li>
                                    <li>Add a title like: <code>${escapeHtml(commitMessage(username))}</code></li>
                                    <li>Click <strong>"Create pull request"</strong></li>
                                </ol>
                                <div class="alert alert-success mt-3 mb-0">
                                    <strong>🎉 That's it!</strong> The pull request runs the same tests in CI. Once it's merged, you'll appear on the public scoreboard and get your badge.
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <div class="mt-3">
                    <small class="text-muted">
                        <strong>💡 Tip:</strong> Make sure you forked the repository first. If you cloned the original repository directly,
                        you won't be able to push changes or create pull requests.
                    </small>
                </div>
            </div>`;
    }

    function wireSubmissionButtons(username) {
        const copyButton = document.getElementById('copy-commands-btn');
        copyButton.addEventListener('click', () => {
            copyText(gitCommands(username).join('\n')).then(() => {
                showToast('Success', 'Git commands copied to clipboard!', 'success');
                copyButton.textContent = '✅ Copied!';
                setTimeout(() => { copyButton.textContent = '📋 Copy Git Commands'; }, 2000);
            }).catch(error => showToast('Error', 'Failed to copy: ' + error.message, 'error'));
        });

        const saveButton = document.getElementById('save-filesystem-btn');
        saveButton.addEventListener('click', async () => {
            saveButton.disabled = true;
            saveButton.innerHTML = '<span class="spinner-border spinner-border-sm" role="status" aria-hidden="true"></span> Saving...';
            try {
                const code = editor.getValue();
                const data = isCrate
                    ? await postJson('/api/crates-save-to-filesystem', { username, crateName: page.crate, challengeId: page.slug, code })
                    : await postJson('/api/save-to-filesystem', { username, challengeId: page.number, code });
                showToast('Success', 'Solution saved to filesystem!', 'success');
                // The saved file is now the newest copy of the work.
                localStorage.removeItem(draftKey);
                const previous = document.getElementById('saved-next-steps');
                if (previous) previous.remove();
                document.getElementById('submission-actions').insertAdjacentHTML('afterend', savedHtml(data, username));
                saveButton.textContent = '✅ Saved!';
                setTimeout(() => { saveButton.textContent = '💾 Save to Filesystem'; }, 2000);
            } catch (error) {
                showToast('Error', 'Failed to save: ' + error.message, 'error');
                saveButton.textContent = '💾 Save to Filesystem';
            } finally {
                saveButton.disabled = false;
            }
        });
    }

    function savedHtml(data, username) {
        const fork = `https://github.com/${encodeURIComponent(username)}/rust-interview-practice`;
        return `
            <div class="mt-3 mb-3 p-3 bg-light rounded" id="saved-next-steps">
                <h6>✅ Solution Saved to <code>${escapeHtml(data.filePath)}</code>. Next Steps:</h6>
                <div class="row">
                    <div class="col-md-6">
                        <h6 class="text-primary">1. Commit &amp; Push to Your Fork:</h6>
                        <div class="bg-dark text-light p-2 rounded small">
                            <pre class="mb-0 text-light"><code>${escapeHtml((data.gitCommands || []).join('\n'))}</code></pre>
                        </div>
                    </div>
                    <div class="col-md-6">
                        <h6 class="text-success">2. Create Pull Request:</h6>
                        <ol class="small">
                            <li>Go to <a href="${escapeHtml(fork)}" target="_blank" rel="noopener">your fork on GitHub</a></li>
                            <li>Click the "Contribute" button</li>
                            <li>Click "Open pull request"</li>
                            <li>Add title: "${escapeHtml(commitMessage(username))}"</li>
                            <li>Submit your PR! 🎉</li>
                        </ol>
                    </div>
                </div>
                <div class="alert alert-info mt-2 mb-0 small">
                    <strong>🔗 Direct Link:</strong> After pushing, GitHub will often show a banner with a direct "Compare &amp; pull request" button for convenience.
                </div>
            </div>`;
    }

    // The scoreboard tab, loaded the first time it's opened.
    const scoreboardTab = document.getElementById('scoreboard-tab');
    if (scoreboardTab) {
        let loaded = false;
        scoreboardTab.addEventListener('click', () => {
            if (loaded) return;
            loaded = true;
            loadMiniScoreboard();
        });
    }

    async function loadMiniScoreboard() {
        const container = document.getElementById('mini-scoreboard-container');
        try {
            const response = await fetch(`/api/scoreboard/${page.number}`);
            if (!response.ok) throw new Error(`the server answered ${response.status}`);
            const entries = await response.json();
            if (entries.length === 0) {
                container.innerHTML = `
                    <div class="text-center py-4">
                        <i class="bi bi-trophy-fill text-muted" style="font-size: 2rem;"></i>
                        <p class="text-muted mt-2 mb-0">No submissions yet</p>
                        <small class="text-muted">Be the first to solve this challenge!</small>
                    </div>`;
                return;
            }
            const solved = entries.filter(entry => entry.completed).length;
            const rate = Math.round(solved * 100 / entries.length);
            let html = `
                <div class="mb-3">
                    <div class="row text-center">
                        <div class="col-4">
                            <div class="text-primary"><i class="bi bi-people-fill"></i></div>
                            <div class="fw-bold">${entries.length}</div>
                            <small class="text-muted">Participants</small>
                        </div>
                        <div class="col-4">
                            <div class="text-success"><i class="bi bi-check-circle-fill"></i></div>
                            <div class="fw-bold">${rate}%</div>
                            <small class="text-muted">Success Rate</small>
                        </div>
                        <div class="col-4">
                            <div class="text-warning"><i class="bi bi-speedometer2"></i></div>
                            <div class="fw-bold">${escapeHtml(page.difficulty)}</div>
                            <small class="text-muted">Difficulty</small>
                        </div>
                    </div>
                </div>
                <div class="border rounded">`;
            const top = entries.slice(0, 5);
            top.forEach((entry, index) => {
                const rank = index + 1;
                const medal = rank === 1 ? '🥇' : rank === 2 ? '🥈' : rank === 3 ? '🥉' : `#${rank}`;
                const name = escapeHtml(entry.username);
                const when = entry.submittedAt ? formatDate(entry.submittedAt) : '';
                html += `
                    <div class="p-3 ${index < top.length - 1 ? 'border-bottom' : ''}">
                        <div class="d-flex align-items-center">
                            <div class="me-3 text-center" style="min-width: 40px;">
                                <span class="badge bg-primary">${medal}</span>
                            </div>
                            <img src="https://github.com/${encodeURIComponent(entry.username)}.png?size=64" class="rounded-circle me-3" style="width: 32px; height: 32px;" alt="">
                            <div class="flex-grow-1">
                                <div class="fw-bold">${name}</div>
                                <small class="text-muted">${escapeHtml(when)}</small>
                            </div>
                            <div class="text-end">
                                ${entry.completed
                                    ? '<span class="badge bg-success">SOLVED</span>'
                                    : `<span class="badge bg-warning text-dark">${entry.passed}/${entry.total}</span>`}
                            </div>
                        </div>
                    </div>`;
            });
            html += '</div>';
            if (entries.length > 5) {
                html += `
                    <div class="text-center mt-3">
                        <small class="text-muted">... and ${entries.length - 5} more participants</small>
                    </div>`;
            }
            container.innerHTML = html;
        } catch (error) {
            console.error('Error loading the scoreboard:', error);
            container.innerHTML = `
                <div class="text-center py-4">
                    <i class="bi bi-exclamation-triangle text-warning" style="font-size: 2rem;"></i>
                    <p class="text-muted mt-2 mb-0">Error loading scoreboard</p>
                    <small class="text-muted">Please try refreshing the page</small>
                </div>`;
        }
    }

    // Hints, shown one at a time.
    function initializeHints() {
        const hints = Array.from(document.querySelectorAll('#hints-container .hint-item'));
        const showButton = document.getElementById('show-hint-btn');
        const resetButton = document.getElementById('reset-hints-btn');
        const progress = document.getElementById('hints-progress');
        let shown = 0;

        function update() {
            progress.textContent = shown;
            showButton.classList.toggle('d-none', shown >= hints.length && hints.length > 0);
            resetButton.classList.toggle('d-none', shown === 0);
        }

        showButton.addEventListener('click', () => {
            if (shown >= hints.length) return;
            const hint = hints[shown];
            hint.classList.remove('d-none');
            hint.style.animation = 'slideIn 0.3s ease-in-out';
            hint.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
            shown += 1;
            update();
        });
        resetButton.addEventListener('click', () => {
            hints.forEach(hint => hint.classList.add('d-none'));
            shown = 0;
            update();
        });
        update();
    }
});
