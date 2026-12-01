// The profile in the navigation bar: who you are, your progress, your rank
// and your badge.
'use strict';

(function () {
    const REPO = 'RezaSi/rust-interview-practice';
    const SOURCE_TEXT = {
        'remote-origin': 'Auto-detected from git remote',
        'git-config': 'Auto-detected from git config',
        'localStorage': 'Saved in this browser',
        'manual': 'Manually entered',
    };

    let currentUsername = '';
    // The username the page works with; other scripts read it from here.
    window.currentUsername = () => currentUsername;

    function element(id) {
        return document.getElementById(id);
    }

    // The server reads the cookie to show your saved solutions and progress.
    function setUsernameCookie(name) {
        document.cookie = `username=${encodeURIComponent(name)}; max-age=${30 * 24 * 3600}; path=/; samesite=lax`;
    }

    function showLoading(text) {
        element('profile-loading').style.display = 'flex';
        element('profile-display').style.display = 'none';
        element('username-input-container').style.display = 'none';
        element('profile-loading').querySelector('.loading-text').textContent = text;
    }

    function showInput() {
        element('profile-loading').style.display = 'none';
        element('profile-display').style.display = 'none';
        element('username-input-container').style.display = 'block';
        updateHelpVisibility();
    }

    function showProfile(name, source) {
        currentUsername = name;
        setUsernameCookie(name);
        element('username').value = name;
        element('profile-loading').style.display = 'none';
        element('username-input-container').style.display = 'none';
        element('profile-display').style.display = 'block';
        element('profile-avatar').src = `https://github.com/${encodeURIComponent(name)}.png?size=64`;
        element('profile-avatar').alt = name;
        element('profile-username').textContent = name;
        element('profile-source-text').textContent = SOURCE_TEXT[source] || 'GitHub username';
        element('view-github-profile').href = `https://github.com/${encodeURIComponent(name)}`;
        element('badge-markdown').value =
            `[![Rust Interview Practice](https://raw.githubusercontent.com/${REPO}/main/badges/${name}.svg)](https://github.com/${REPO})`;
        loadProfileBadge(name);
        refreshUserAttempts(name);
        document.dispatchEvent(new CustomEvent('username-changed', { detail: { username: name } }));
    }

    function updateHelpVisibility() {
        const input = element('username');
        const icon = element('username-help-icon');
        const tooltip = element('username-help-tooltip');
        if (!input.value.trim()) {
            icon.style.display = 'block';
            setTimeout(() => {
                if (!input.value.trim()) tooltip.classList.add('show');
            }, 1000);
        } else {
            icon.style.display = 'none';
            tooltip.classList.remove('show');
        }
    }

    // A username you chose here wins over the one git suggests.
    async function loadUsername() {
        showLoading('Detecting username...');
        const saved = localStorage.getItem('githubUsername');
        if (isValidUsername(saved)) {
            showProfile(saved, 'localStorage');
            return;
        }
        try {
            const response = await fetch('/api/git-username');
            if (response.ok) {
                const data = await response.json();
                if (data.success && isValidUsername(data.username)) {
                    showProfile(data.username, data.source);
                    return;
                }
            }
        } catch (error) {
            console.log('Could not detect a username from git:', error.message);
        }
        showInput();
    }

    // Updates the progress numbers in the profile menu, and lets the page
    // update its challenge cards.
    async function refreshUserAttempts(name) {
        try {
            const response = await fetch('/api/refresh-attempts', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ username: name }),
            });
            if (!response.ok) return;
            const data = await response.json();
            if (!data.success) return;
            updateProfileStatistics(data.attemptedIds || {}, data.scores || {});
            if (typeof window.updateChallengeDisplay === 'function') {
                window.updateChallengeDisplay(data);
            }
        } catch (error) {
            console.error('Error refreshing your progress:', error);
        }
    }

    function updateProfileStatistics(attemptedIds, scores) {
        const scoreList = Object.values(scores);
        const completed = scoreList.filter(score => score >= 100).length;
        const average = scoreList.length
            ? Math.round(scoreList.reduce((sum, score) => sum + score, 0) / scoreList.length)
            : 0;
        element('stat-attempted').textContent = Object.keys(attemptedIds).length;
        element('stat-completed').textContent = completed;
        element('stat-average').textContent = average + '%';
        updateMainScoreboardRank(currentUsername, completed);
    }

    async function updateMainScoreboardRank(name, completed) {
        const rank = element('stat-rank');
        try {
            const response = await fetch(`/api/main-scoreboard-rank?username=${encodeURIComponent(name)}`);
            const data = response.ok ? await response.json() : null;
            if (!data || !data.success) {
                setFallbackRank(rank, completed);
                return;
            }
            if (data.rank > 0) {
                rank.textContent = `#${data.rank}`;
                rank.className = 'fw-bold ' + (data.rank === 1 ? 'text-warning'
                    : data.rank <= 3 ? 'text-info'
                    : data.rank <= 10 ? 'text-success'
                    : 'text-primary');
            } else {
                rank.textContent = 'Unranked';
                rank.className = 'fw-bold text-secondary';
            }
        } catch (error) {
            setFallbackRank(rank, completed);
        }
    }

    function setFallbackRank(rank, completed) {
        rank.textContent = completed >= 20 ? 'Master'
            : completed >= 15 ? 'Expert'
            : completed >= 10 ? 'Advanced'
            : completed >= 5 ? 'Intermediate'
            : completed > 0 ? 'Beginner'
            : 'Unranked';
        rank.className = 'fw-bold text-secondary';
    }

    // The compact badge, if the scoreboard has made one for you yet.
    function loadProfileBadge(name) {
        const container = element('profile-badge-container');
        const loading = element('profile-badge-loading');
        const error = element('profile-badge-error');
        container.style.display = 'none';
        loading.style.display = 'block';
        error.style.display = 'none';
        const url = `https://raw.githubusercontent.com/${REPO}/main/badges/${encodeURIComponent(name)}_compact.svg`;
        const probe = new Image();
        probe.onload = () => {
            element('profile-badge').src = url;
            container.style.display = 'block';
            loading.style.display = 'none';
        };
        probe.onerror = () => {
            loading.style.display = 'none';
            error.style.display = 'block';
        };
        probe.src = url;
    }

    function copyBadgeMarkdown() {
        const markdown = element('badge-markdown');
        const success = element('copy-success');
        const icon = element('copy-icon');
        copyText(markdown.value).then(() => {
            success.style.display = 'block';
            icon.className = 'bi bi-check-circle';
            setTimeout(() => {
                success.style.display = 'none';
                icon.className = 'bi bi-clipboard';
            }, 2000);
        }).catch(error => console.error('Failed to copy:', error));
    }

    document.addEventListener('DOMContentLoaded', () => {
        const input = element('username');
        const icon = element('username-help-icon');
        const tooltip = element('username-help-tooltip');
        const tooltipText = tooltip.innerHTML;

        icon.addEventListener('mouseenter', () => tooltip.classList.add('show'));
        icon.addEventListener('mouseleave', () => {
            if (input.value.trim()) tooltip.classList.remove('show');
        });
        icon.addEventListener('click', () => {
            tooltip.classList.toggle('show');
            input.focus();
        });
        input.addEventListener('input', updateHelpVisibility);
        input.addEventListener('focus', () => {
            if (input.value.trim()) tooltip.classList.remove('show');
        });
        input.addEventListener('blur', () => {
            setTimeout(() => {
                if (!input.value.trim() && !tooltip.matches(':hover') && !icon.matches(':hover')) {
                    tooltip.classList.add('show');
                }
            }, 200);
        });
        input.addEventListener('change', () => {
            const name = input.value.trim();
            if (!name) return;
            if (!isValidUsername(name)) {
                input.classList.add('is-invalid');
                tooltip.textContent = 'That isn\'t a valid GitHub username';
                tooltip.classList.add('show');
                return;
            }
            input.classList.remove('is-invalid');
            tooltip.innerHTML = tooltipText;
            localStorage.setItem('githubUsername', name);
            showProfile(name, 'manual');
        });
        input.addEventListener('keydown', event => {
            if (event.key === 'Enter') input.dispatchEvent(new Event('change'));
        });

        element('change-username').addEventListener('click', event => {
            event.preventDefault();
            showInput();
            input.focus();
            input.select();
        });
        element('refresh-progress').addEventListener('click', event => {
            event.preventDefault();
            if (currentUsername) refreshUserAttempts(currentUsername);
        });
        element('copy-badge-btn').addEventListener('click', copyBadgeMarkdown);

        loadUsername();
    });
})();
