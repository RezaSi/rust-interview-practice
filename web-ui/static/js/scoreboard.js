// The main leaderboard: everyone who completed a classic challenge.
'use strict';

document.addEventListener('DOMContentLoaded', () => {
    const loadingState = document.getElementById('loading-state');
    const loadingHtml = loadingState.innerHTML;
    const content = document.getElementById('leaderboard-content');
    const podiumSection = document.getElementById('podium-section');
    const legendSection = document.getElementById('legend-section');
    const tbody = document.getElementById('leaderboard-tbody');

    async function loadLeaderboard() {
        loadingState.innerHTML = loadingHtml;
        loadingState.style.display = 'block';
        content.style.display = 'none';
        try {
            const response = await fetch('/api/main-leaderboard');
            const data = await response.json();
            if (data.success && data.leaderboard.length > 0) {
                render(data.leaderboard, data.totalChallenges || 0);
                loadingState.style.display = 'none';
                content.style.display = 'block';
                legendSection.style.display = 'block';
            } else {
                showEmptyState();
            }
        } catch (error) {
            console.error('Error loading the leaderboard:', error);
            showErrorState();
        }
    }

    function render(leaderboard, totalChallenges) {
        if (leaderboard.length >= 3) {
            renderPodium(leaderboard.slice(0, 3));
            podiumSection.style.display = 'block';
        } else {
            podiumSection.style.display = 'none';
        }
        tbody.innerHTML = leaderboard.map(user => rowHtml(user, totalChallenges)).join('');
    }

    function renderPodium(topThree) {
        const container = document.getElementById('podium-container');
        // Second, first, third, like a podium.
        container.innerHTML = [topThree[1], topThree[0], topThree[2]].filter(Boolean).map(user => {
            const place = user.rank === 1 ? 'first' : user.rank === 2 ? 'second' : 'third';
            return `
                <div class="col-md-4 mb-3">
                    <div class="card podium-card ${place} text-center p-3">
                        <div class="podium-rank ${place}">${user.rank}</div>
                        <img src="https://github.com/${encodeURIComponent(user.username)}.png?size=160" alt=""
                             class="rounded-circle mx-auto mb-3" style="width: 80px; height: 80px; border: 3px solid white;">
                        <h5 class="mb-2">${escapeHtml(user.username)}</h5>
                        <p class="mb-2"><strong>${user.completedCount}</strong> challenges solved</p>
                        <p class="mb-0 small">${user.completionRate.toFixed(1)}% completion rate</p>
                        <div class="mt-2">
                            <span class="badge bg-primary achievement-badge">${escapeHtml(user.achievement)}</span>
                        </div>
                    </div>
                </div>`;
        }).join('');
    }

    function rowHtml(user, totalChallenges) {
        const badge = user.rank === 1 ? 'top-1' : user.rank <= 3 ? 'top-3' : user.rank <= 10 ? 'top-10' : 'other';
        let indicators = '';
        for (let number = 1; number <= totalChallenges; number++) {
            const done = user.completedChallenges[number] === true;
            indicators += `<span class="challenge-indicator ${done ? 'completed' : 'not-completed'}" title="Challenge ${number}: ${done ? 'Completed' : 'Not completed'}">${done ? '✓' : '•'}</span>`;
        }
        const name = escapeHtml(user.username);
        const profile = `https://github.com/${encodeURIComponent(user.username)}`;
        return `
            <tr>
                <td class="text-center">
                    <div class="rank-badge ${badge}">${user.rank}</div>
                </td>
                <td>
                    <div class="d-flex align-items-center">
                        <img src="${profile}.png?size=80" class="avatar-small me-3" alt="">
                        <div>
                            <div class="fw-bold">${name}</div>
                            <div>
                                <a href="${profile}" target="_blank" rel="noopener" class="small text-muted text-decoration-none">
                                    <i class="bi bi-github"></i> View Profile
                                </a>
                            </div>
                        </div>
                    </div>
                </td>
                <td class="text-center">
                    <div class="fw-bold text-primary fs-5">${user.completedCount}</div>
                    <small class="text-muted">challenges</small>
                </td>
                <td class="text-center">
                    <div class="fw-bold text-success">${user.completionRate.toFixed(1)}%</div>
                    <small class="text-muted">complete</small>
                </td>
                <td class="text-center">
                    <span class="badge bg-primary achievement-badge">${escapeHtml(user.achievement)}</span>
                </td>
                <td>
                    <div style="line-height: 1.2;">${indicators}</div>
                </td>
            </tr>`;
    }

    function showEmptyState() {
        loadingState.innerHTML = `
            <div class="text-center py-5">
                <i class="bi bi-trophy" style="font-size: 3rem; color: #6c757d;"></i>
                <h4 class="mt-3 text-muted">No Rankings Yet</h4>
                <p class="text-muted">Be the first to complete a challenge and claim the top spot!</p>
                <a href="/" class="btn btn-primary">Browse Challenges</a>
            </div>`;
    }

    function showErrorState() {
        loadingState.innerHTML = `
            <div class="text-center py-5">
                <i class="bi bi-exclamation-triangle" style="font-size: 3rem; color: #dc3545;"></i>
                <h4 class="mt-3 text-danger">Error Loading Leaderboard</h4>
                <p class="text-muted">Failed to load leaderboard data. Please try again.</p>
                <button class="btn btn-primary" id="retry-leaderboard">Retry</button>
            </div>`;
        document.getElementById('retry-leaderboard').addEventListener('click', loadLeaderboard);
    }

    document.getElementById('refresh-leaderboard').addEventListener('click', loadLeaderboard);
    loadLeaderboard();
});
