// The interview simulator: pick challenges, set a time limit, solve them
// against the clock, and get help from the AI assistant.
'use strict';

document.addEventListener('DOMContentLoaded', () => {
    const page = readPageData();
    const allChallenges = page.challenges || [];
    const historyKey = 'interview_history_v1';
    const sessionKeyPrefix = 'interview_session_v1_';
    const selectedIds = new Set();
    let editor = null;
    let currentSession = null;
    let timerInterval = null;
    let activeFilter = 'all';

    const byId = id => document.getElementById(id);

    function loadHistory() {
        try {
            const data = JSON.parse(localStorage.getItem(historyKey) || '[]');
            return Array.isArray(data) ? data : [];
        } catch (error) {
            return [];
        }
    }

    function saveHistory(history) {
        localStorage.setItem(historyKey, JSON.stringify(history));
    }

    function renderHistory() {
        const container = byId('history-list');
        const history = loadHistory();
        if (!history.length) {
            container.innerHTML = `
                <div class="text-muted text-center py-3">
                    <i class="bi bi-journal-x fs-2 d-block mb-2"></i>
                    No interviews yet. Start your first interview to see your progress!
                </div>`;
            return;
        }
        container.innerHTML = history.slice().reverse().map(item => {
            const started = new Date(item.startedAt);
            // History lives in localStorage; treat every value as untrusted.
            const tests = `${Number(item.totalTestsPassed) || 0}/${Number(item.totalTests) || 0}`;
            const ids = Array.isArray(item.challengeIds) ? item.challengeIds : [];
            const solved = `${Number(item.solvedChallenges) || 0}/${Number(item.totalChallenges) || ids.length}`;
            const color = item.score >= 80 ? 'success' : item.score >= 60 ? 'warning' : 'danger';
            return `
                <div class="card border-0 shadow-sm mb-3">
                    <div class="card-body">
                        <div class="d-flex justify-content-between">
                            <div>
                                <h6 class="mb-1">${escapeHtml(item.title || 'Custom Interview')}</h6>
                                <div class="small text-muted">
                                    <i class="bi bi-calendar me-1"></i>${escapeHtml(started.toLocaleString())} •
                                    <i class="bi bi-clock me-1"></i>${Number(item.duration) || 0}m •
                                    <i class="bi bi-list-check me-1"></i>${ids.length} challenges
                                </div>
                            </div>
                            <div class="text-end">
                                <div class="badge bg-${color} fs-6 mb-1">Score: ${Number(item.score) || 0}%</div>
                                <div class="small text-muted">Solved: ${solved}</div>
                                <div class="small text-muted">Tests: ${tests}</div>
                            </div>
                        </div>
                    </div>
                </div>`;
        }).join('');
    }

    function startTimer(minutes) {
        const endAt = currentSession.startedAt + minutes * 60 * 1000;
        const timer = byId('timer');
        clearInterval(timerInterval);
        const tick = () => {
            const remaining = Math.max(0, endAt - Date.now());
            const m = Math.floor(remaining / 60000);
            const s = Math.floor((remaining % 60000) / 1000);
            timer.textContent = `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
            if (remaining === 0) {
                clearInterval(timerInterval);
                finishInterview();
            }
        };
        tick();
        timerInterval = setInterval(tick, 250);
    }

    function persistSession() {
        if (!currentSession) return;
        localStorage.setItem(sessionKeyPrefix + currentSession.id, JSON.stringify(currentSession));
    }

    function initSession(challengeIds, duration) {
        currentSession = {
            id: Date.now().toString(36),
            title: `Interview ${new Date().toLocaleString()}`,
            username: window.currentUsername ? window.currentUsername() : '',
            challengeIds: challengeIds.map(Number).sort((a, b) => a - b),
            duration,
            startedAt: Date.now(),
            answers: {},
            results: {},
        };
        persistSession();
    }

    function currentChallengeId() {
        if (!currentSession) return null;
        const id = Number(byId('challenge-id').textContent);
        return currentSession.challengeIds.includes(id) ? id : currentSession.challengeIds[0];
    }

    function renderPager() {
        const pager = byId('question-pager');
        pager.innerHTML = '';
        const currentId = currentChallengeId();
        currentSession.challengeIds.forEach((id, index) => {
            const button = document.createElement('button');
            button.type = 'button';
            const result = currentSession.results[id];
            const solved = result && result.testsTotal > 0 && result.testsPassed === result.testsTotal;
            button.className = 'btn ' + (id === currentId ? 'btn-primary' : solved ? 'btn-outline-success' : 'btn-outline-secondary');
            button.textContent = String(index + 1);
            button.title = `#${id}`;
            button.addEventListener('click', () => openChallenge(id));
            pager.appendChild(button);
        });
    }

    async function openChallenge(id) {
        if (!editor) {
            editor = createEditor('editor', '', false);
            editor.commands.addCommand({
                name: 'runTests',
                bindKey: { win: 'Ctrl-Enter', mac: 'Command-Enter' },
                exec: runTestsForCurrent,
            });
        }
        // Keep the code of the challenge being left.
        const leaving = Number(byId('challenge-id').textContent);
        if (leaving && currentSession.challengeIds.includes(leaving)) {
            currentSession.answers[leaving] = editor.getValue();
            persistSession();
        }
        byId('challenge-container').style.display = 'block';
        byId('challenge-placeholder').style.display = 'none';

        let challenge;
        try {
            const response = await fetch(`/api/challenges/${id}`);
            if (!response.ok) throw new Error(`the server answered ${response.status}`);
            challenge = await response.json();
        } catch (error) {
            byId('test-output').textContent = `Couldn't load challenge ${id}: ${error.message}`;
            return;
        }
        byId('challenge-title').textContent = challenge.title;
        byId('challenge-id').textContent = challenge.id;
        byId('challenge-difficulty').textContent = challenge.difficulty;
        byId('preview-challenge-title').textContent = challenge.title;
        byId('preview-challenge-id').textContent = challenge.id;
        const description = byId('preview-description');
        // Rendered on the server from the challenge's README.
        description.innerHTML = challenge.descriptionHtml || '';
        highlightCode(description);

        const saved = currentSession.answers[id];
        editor.setValue(saved !== undefined ? saved : challenge.template || '', -1);
        editor.resize();
        const result = currentSession.results[id];
        byId('test-output').innerHTML = result && result.output ? formatTestOutput(result.output) : '';
        byId('exec-time').style.display = 'none';
        renderPager();
        bootstrap.Tab.getOrCreateInstance(byId('problem-tab')).show();
    }

    async function runTestsForCurrent() {
        const id = currentChallengeId();
        if (!id) return;
        const code = editor.getValue();
        const button = byId('run-tests');
        if (button.disabled) return;
        const label = button.querySelector('.btn-label');
        const spinner = button.querySelector('.spinner-border');
        const output = byId('test-output');
        const execTime = byId('exec-time');

        button.disabled = true;
        spinner.classList.remove('d-none');
        label.innerHTML = '<i class="bi bi-hourglass-split"></i> Testing...';
        output.innerHTML = '<div class="d-flex align-items-center text-muted"><div class="spinner-border spinner-border-sm me-2" role="status"></div> Running tests...</div>';
        execTime.style.display = 'none';

        try {
            const response = await fetch('/api/run', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ challengeId: id, code }),
            });
            const data = await response.json();
            if (!response.ok) throw new Error(data.error || `the server answered ${response.status}`);
            currentSession.answers[id] = code;
            currentSession.results[id] = {
                passed: data.passed,
                testsPassed: data.testsPassed,
                testsTotal: data.testsTotal,
                executionMs: data.executionMs,
                output: data.output,
            };
            persistSession();
            const summary = data.compiled
                ? `${data.testsPassed} of ${data.testsTotal} tests passed\n\n`
                : (data.timedOut ? '' : 'The code didn\'t compile.\n\n');
            output.innerHTML = formatTestOutput(summary + (data.output || ''));
            execTime.textContent = `Execution time: ${formatExecutionTime(data.executionMs || 0)}`;
            execTime.style.display = 'block';
            renderPager();
        } catch (error) {
            output.innerHTML = `<span class="text-danger">Failed to run tests: ${escapeHtml(error.message)}</span>`;
        } finally {
            button.disabled = false;
            spinner.classList.add('d-none');
            label.innerHTML = '<i class="bi bi-play"></i> Run Tests';
        }
    }

    function saveProgress() {
        const id = currentChallengeId();
        if (!id || !editor) return;
        currentSession.answers[id] = editor.getValue();
        persistSession();
    }

    function computeScore() {
        let solved = 0;
        let testsPassed = 0;
        let testsRun = 0;
        for (const id of currentSession.challengeIds) {
            const result = currentSession.results[id];
            if (!result) continue;
            testsRun += result.testsTotal || 0;
            testsPassed += result.testsPassed || 0;
            if (result.testsTotal > 0 && result.testsPassed === result.testsTotal) solved += 1;
        }
        const total = currentSession.challengeIds.length;
        return {
            score: total ? Math.round(solved / total * 100) : 0,
            testsPassed,
            testsRun,
            solved,
            total,
        };
    }

    function finishInterview() {
        if (!currentSession) return;
        saveProgress();
        const result = computeScore();
        const history = loadHistory();
        history.push({
            title: currentSession.title,
            username: currentSession.username,
            startedAt: currentSession.startedAt,
            duration: currentSession.duration,
            challengeIds: currentSession.challengeIds,
            score: result.score,
            totalTestsPassed: result.testsPassed,
            totalTests: result.testsRun,
            solvedChallenges: result.solved,
            totalChallenges: result.total,
        });
        saveHistory(history);
        renderHistory();
        clearInterval(timerInterval);
        localStorage.removeItem(sessionKeyPrefix + currentSession.id);
        byId('interview-session').style.display = 'none';
        byId('setup').style.display = 'block';
        showResults(result);
        currentSession = null;
    }

    function showResults(result) {
        const color = result.score >= 80 ? 'success' : result.score >= 60 ? 'warning' : 'danger';
        byId('results-header').className = `modal-header text-white bg-${color}`;
        byId('results-score').className = `display-1 fw-bold text-${color}`;
        byId('results-score').textContent = `${result.score}%`;
        byId('results-solved').textContent = result.solved;
        byId('results-total').textContent = result.total;
        byId('results-tests-passed').textContent = result.testsPassed;
        byId('results-tests-run').textContent = result.testsRun;
        const message = byId('results-message');
        if (result.score >= 80) {
            message.className = 'alert alert-success mb-0';
            message.innerHTML = '<i class="bi bi-star-fill me-2"></i>Excellent work! You\'re ready for technical interviews.';
        } else if (result.score >= 60) {
            message.className = 'alert alert-warning mb-0';
            message.innerHTML = '<i class="bi bi-lightbulb me-2"></i>Good job! Keep practicing to improve your score.';
        } else {
            message.className = 'alert alert-info mb-0';
            message.innerHTML = '<i class="bi bi-arrow-repeat me-2"></i>Keep practicing! Every interview makes you stronger.';
        }
        bootstrap.Modal.getOrCreateInstance(byId('resultsModal')).show();
    }

    // Setup: choosing challenges
    const checkboxes = byId('challenge-checkboxes');
    const toStep2 = byId('to-step-2');

    function updateSelectedCount() {
        byId('selected-count').textContent = selectedIds.size;
        toStep2.disabled = selectedIds.size === 0;
    }

    function filteredChallenges() {
        const term = (byId('challenge-search').value || '').toLowerCase().trim();
        const compactTerm = term.replace(/\s+/g, '');
        return allChallenges.filter(challenge => {
            const matchesDifficulty = activeFilter === 'all' || challenge.difficulty === activeFilter;
            const text = `#${challenge.id} ${challenge.title}`.toLowerCase();
            const matchesTerm = !term || text.includes(term) || text.replace(/\s+/g, '').includes(compactTerm);
            return matchesDifficulty && matchesTerm;
        }).sort((a, b) => a.id - b.id);
    }

    function renderCheckboxes() {
        checkboxes.innerHTML = filteredChallenges().map(challenge => {
            const icon = challenge.difficulty === 'beginner' ? 'bi-star'
                : challenge.difficulty === 'intermediate' ? 'bi-star-fill' : 'bi-stars';
            const color = challenge.difficulty === 'beginner' ? 'bg-success'
                : challenge.difficulty === 'intermediate' ? 'bg-warning' : 'bg-danger';
            const label = challenge.difficulty.charAt(0).toUpperCase() + challenge.difficulty.slice(1);
            return `
                <label class="list-group-item d-flex align-items-center gap-3 py-3 border-0 border-bottom" style="cursor: pointer;">
                    <input class="form-check-input" type="checkbox" value="${challenge.id}" ${selectedIds.has(challenge.id) ? 'checked' : ''}>
                    <div class="flex-grow-1">
                        <div class="d-flex justify-content-between align-items-center">
                            <div class="fw-semibold text-primary">#${challenge.id} - ${escapeHtml(challenge.title)}</div>
                            <span class="badge ${color} px-2 py-1"><i class="bi ${icon} me-1"></i>${label}</span>
                        </div>
                    </div>
                </label>`;
        }).join('');
        checkboxes.querySelectorAll('input[type="checkbox"]').forEach(box => {
            box.addEventListener('change', () => {
                const id = Number(box.value);
                if (box.checked) selectedIds.add(id); else selectedIds.delete(id);
                updateSelectedCount();
            });
        });
    }

    const step1 = byId('step-1');
    const filterButtons = Array.from(step1.querySelectorAll('button[data-filter]'));
    filterButtons.forEach(button => {
        button.addEventListener('click', event => {
            event.preventDefault();
            filterButtons.forEach(other => other.classList.remove('active'));
            button.classList.add('active');
            activeFilter = button.dataset.filter;
            renderCheckboxes();
        });
    });
    byId('challenge-search').addEventListener('input', renderCheckboxes);
    toStep2.addEventListener('click', () => byId('step-2').scrollIntoView({ behavior: 'smooth' }));
    byId('back-to-step-1').addEventListener('click', () => step1.scrollIntoView({ behavior: 'smooth' }));

    byId('start-interview').addEventListener('click', async () => {
        const error = byId('setup-error');
        const duration = parseInt(byId('interview-duration').value || '0', 10);
        error.classList.add('d-none');
        if (selectedIds.size === 0) {
            error.textContent = 'Select at least one challenge.';
            error.classList.remove('d-none');
            return;
        }
        if (!(duration >= 5 && duration <= 240)) {
            error.textContent = 'Enter a duration between 5 and 240 minutes.';
            error.classList.remove('d-none');
            return;
        }
        initSession(Array.from(selectedIds), duration);
        byId('setup').style.display = 'none';
        byId('interview-session').style.display = 'block';
        byId('challenge-id').textContent = '';
        byId('session-meta').textContent = `${currentSession.challengeIds.length} challenges • ${duration}m`;
        startTimer(duration);
        window.scrollTo({ top: 0, behavior: 'smooth' });
        setTimeout(() => openChallenge(currentSession.challengeIds[0]), 300);
    });

    byId('run-tests').addEventListener('click', runTestsForCurrent);
    byId('save-progress').addEventListener('click', () => {
        saveProgress();
        const button = byId('save-progress');
        const original = button.innerHTML;
        button.innerHTML = '<i class="bi bi-check2 me-2 text-success"></i>Saved';
        setTimeout(() => { button.innerHTML = original; }, 1500);
    });

    function gotoRelative(delta) {
        if (!currentSession) return;
        const ids = currentSession.challengeIds;
        const index = Math.max(0, ids.indexOf(currentChallengeId()));
        const target = ids[Math.min(ids.length - 1, Math.max(0, index + delta))];
        if (target !== currentChallengeId()) openChallenge(target);
    }
    byId('prev-question').addEventListener('click', () => gotoRelative(-1));
    byId('next-question').addEventListener('click', () => gotoRelative(1));

    byId('finish-interview').addEventListener('click', () => {
        if (!currentSession) return;
        const remaining = Math.max(0, currentSession.startedAt + currentSession.duration * 60000 - Date.now());
        const m = Math.floor(remaining / 60000);
        const s = Math.floor((remaining % 60000) / 1000);
        byId('modal-time-remaining').textContent = `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
        byId('modal-challenges-completed').textContent =
            `${Object.keys(currentSession.results).length}/${currentSession.challengeIds.length}`;
        bootstrap.Modal.getOrCreateInstance(byId('finishInterviewModal')).show();
    });
    byId('confirm-finish-interview').addEventListener('click', () => {
        bootstrap.Modal.getOrCreateInstance(byId('finishInterviewModal')).hide();
        finishInterview();
    });
    byId('clear-history').addEventListener('click', () => {
        bootstrap.Modal.getOrCreateInstance(byId('clearHistoryModal')).show();
    });
    byId('confirm-clear-history').addEventListener('click', () => {
        localStorage.removeItem(historyKey);
        renderHistory();
        bootstrap.Modal.getOrCreateInstance(byId('clearHistoryModal')).hide();
    });

    // The AI assistant
    function showAiLoading(message) {
        byId('ai-response-title').textContent = 'AI Thinking...';
        byId('ai-response-content').innerHTML = `
            <div class="text-center">
                <div class="spinner-border spinner-border-sm text-primary me-2" role="status"></div>
                ${escapeHtml(message)}
            </div>`;
        byId('ai-response-area').style.display = 'block';
    }

    function showAiError(message) {
        byId('ai-response-title').textContent = 'AI Error';
        byId('ai-response-content').innerHTML = `
            <div class="alert alert-danger p-2 small mb-0">
                <i class="bi bi-exclamation-triangle me-1"></i>${escapeHtml(message)}
            </div>`;
        byId('ai-response-area').style.display = 'block';
    }

    function showAiContent(title, html) {
        byId('ai-response-title').textContent = title;
        const content = byId('ai-response-content');
        content.innerHTML = html;
        highlightCode(content);
    }

    function needsSession() {
        if (currentSession && currentChallengeId()) return false;
        showAiError('Start an interview first: select challenges, set a duration and click "Start Interview".');
        return true;
    }

    async function askAi(url, body) {
        const response = await fetch(url, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(body),
        });
        const data = await response.json().catch(() => ({}));
        if (!response.ok) throw new Error(data.error || `the server answered ${response.status}`);
        return data;
    }

    const scoreColor = score => (score >= 80 ? 'success' : score >= 60 ? 'warning' : 'danger');
    const severityColor = severity => ({ critical: 'danger', high: 'warning', medium: 'info', low: 'light' }[severity] || 'secondary');

    async function requestReview() {
        if (needsSession()) return;
        const code = editor ? editor.getValue() : '';
        if (!code.trim()) {
            showAiError('Write some code first!');
            return;
        }
        showAiLoading('Getting AI Code Review...');
        const minutes = Math.floor((Date.now() - currentSession.startedAt) / 60000);
        try {
            const review = await askAi('/api/ai/code-review', {
                challengeId: currentChallengeId(),
                code,
                context: `${currentSession.challengeIds.length} challenges, ${minutes} minutes elapsed`,
            });
            showAiContent(`AI Code Review (Score: ${review.overall_score}/100)`, reviewHtml(review));
        } catch (error) {
            showAiError('Failed to get AI review: ' + error.message);
        }
    }

    function reviewHtml(review) {
        let html = `
            <div class="d-flex flex-wrap gap-2 mb-3">
                <span class="badge bg-${scoreColor(review.overall_score)} fs-6">Overall Score: ${Number(review.overall_score) || 0}/100</span>
                <span class="badge bg-info fs-6">Readability: ${Number(review.readability_score) || 0}/100</span>
            </div>
            <div class="mb-3">
                <h6><i class="bi bi-chat-quote-fill me-1"></i>Interviewer Feedback:</h6>
                <div class="alert alert-light p-2 small">
                    <div class="markdown-content p-0">${renderAiMarkdown(review.interviewer_feedback || 'No feedback available')}</div>
                </div>
            </div>`;
        if (Array.isArray(review.issues) && review.issues.length) {
            html += `<div class="mb-3"><h6><i class="bi bi-exclamation-triangle me-1"></i>Issues Found:</h6>
                ${review.issues.map(issue => `
                    <div class="alert alert-${severityColor(issue.severity)} p-2 small mb-1">
                        <div><strong>${escapeHtml(String(issue.type || '').toUpperCase())}</strong>${issue.line_number ? ` <span class="text-muted">line ${Number(issue.line_number)}</span>` : ''}</div>
                        <div class="markdown-content p-0 mt-1">${renderAiMarkdown(issue.description)}</div>
                        ${issue.solution ? `<div class="mt-1"><em>Fix:</em><div class="markdown-content p-0">${renderAiMarkdown(issue.solution)}</div></div>` : ''}
                    </div>`).join('')}
                </div>`;
        }
        if (Array.isArray(review.suggestions) && review.suggestions.length) {
            html += `<div class="mb-3"><h6><i class="bi bi-lightbulb me-1"></i>Suggestions:</h6>
                ${review.suggestions.map(suggestion => `
                    <div class="alert alert-info p-2 small mb-1">
                        <div><strong>${escapeHtml(String(suggestion.category || '').replace(/_/g, ' '))}</strong></div>
                        <div class="markdown-content p-0 mt-1">${renderAiMarkdown(suggestion.description)}</div>
                        ${suggestion.example ? `<div class="mt-1"><em>Example:</em><div class="markdown-content p-0">${renderAiMarkdown(suggestion.example)}</div></div>` : ''}
                    </div>`).join('')}
                </div>`;
        }
        if (review.complexity) {
            const complexity = review.complexity;
            html += `
                <div class="mb-3">
                    <h6><i class="bi bi-speedometer me-1"></i>Complexity Analysis:</h6>
                    <div class="alert alert-light p-2 small mb-0">
                        <div class="mb-2"><strong>Time Complexity:</strong> <code>${escapeHtml(complexity.time_complexity || 'N/A')}</code></div>
                        <div class="mb-2"><strong>Space Complexity:</strong> <code>${escapeHtml(complexity.space_complexity || 'N/A')}</code></div>
                        ${complexity.can_optimize && complexity.optimized_approach
                            ? `<div><strong>Optimization:</strong><div class="markdown-content p-0 mt-1">${renderAiMarkdown(complexity.optimized_approach)}</div></div>`
                            : ''}
                    </div>
                </div>`;
        }
        if (Array.isArray(review.follow_up_questions) && review.follow_up_questions.length) {
            html += `<div class="mb-0"><h6><i class="bi bi-person-check me-1"></i>Follow-up Questions:</h6>
                ${review.follow_up_questions.map(question => `<div class="alert alert-primary p-2 small mb-1"><div class="markdown-content p-0">${renderAiMarkdown(question)}</div></div>`).join('')}
                </div>`;
        }
        return html;
    }

    async function requestQuestions() {
        if (needsSession()) return;
        showAiLoading('Generating Interview Questions...');
        const ids = currentSession.challengeIds;
        try {
            const result = await askAi('/api/ai/interviewer-questions', {
                challengeId: currentChallengeId(),
                code: editor ? editor.getValue() : '',
                userProgress: `challenge ${ids.indexOf(currentChallengeId()) + 1} of ${ids.length}`,
            });
            const questions = Array.isArray(result.questions) ? result.questions : [];
            let html = '<div class="mb-2"><h6><i class="bi bi-person-check me-1"></i>The interviewer asks:</h6></div>';
            html += questions.length
                ? questions.map((question, index) => `
                    <div class="alert alert-primary p-2 small mb-2">
                        <strong>Q${index + 1}:</strong>
                        <div class="markdown-content p-0 mt-2">${renderAiMarkdown(question)}</div>
                    </div>`).join('')
                : '<div class="alert alert-warning p-2 small">No questions available at this time.</div>';
            showAiContent('Interview Questions', html);
        } catch (error) {
            showAiError('Failed to get interview questions: ' + error.message);
        }
    }

    async function requestHint(level) {
        if (needsSession()) return;
        showAiLoading(`Getting Hint (Level ${level})...`);
        try {
            const result = await askAi('/api/ai/code-hint', {
                challengeId: currentChallengeId(),
                code: editor ? editor.getValue() : '',
                hintLevel: level,
            });
            const next = level < 4
                ? `<button class="btn btn-warning btn-sm mt-2" data-next-hint="${level + 1}"><i class="bi bi-lightbulb me-1"></i>Need More Help? (Level ${level + 1})</button>`
                : '';
            showAiContent(`Hint (Level ${level}/4)`, `
                <div class="alert alert-warning p-3 mb-0">
                    <i class="bi bi-lightbulb-fill me-2"></i>
                    <div class="markdown-content p-0 mt-2">${renderAiMarkdown(result.hint || 'No hint available at this time.')}</div>
                    ${next}
                </div>`);
            const nextButton = byId('ai-response-content').querySelector('[data-next-hint]');
            if (nextButton) nextButton.addEventListener('click', () => requestHint(Number(nextButton.dataset.nextHint)));
        } catch (error) {
            showAiError('Failed to get hint: ' + error.message);
        }
    }

    byId('ai-review-btn').addEventListener('click', requestReview);
    byId('ai-questions-btn').addEventListener('click', requestQuestions);
    document.querySelectorAll('[data-hint-level]').forEach(button => {
        button.addEventListener('click', () => requestHint(Number(button.dataset.hintLevel)));
    });

    renderCheckboxes();
    updateSelectedCount();
    renderHistory();
});
