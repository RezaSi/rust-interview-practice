// A crate track's leaderboard.
'use strict';

document.addEventListener('DOMContentLoaded', () => {
    const page = readPageData();
    const loadingState = document.getElementById('loading-state');
    const content = document.getElementById('leaderboard-content');
    const podiumSection = document.getElementById('podium-section');
    const tbody = document.getElementById('leaderboard-tbody');

    async function load() {
        loadingState.style.display = 'block';
        content.style.display = 'none';
        try {
            const response = await fetch(`/api/crate-leaderboard?crate=${encodeURIComponent(page.crate)}`);
            const data = await response.json();
            if (data.success && Array.isArray(data.leaderboard) && data.leaderboard.length > 0) {
                render(data.leaderboard, data.totalChallenges || 0);
                loadingState.style.display = 'none';
                content.style.display = 'block';
            } else {
                showEmptyState();
            }
        } catch (error) {
            console.error('Error loading the leaderboard:', error);
            showErrorState();
        }
    }

    function render(leaderboard, totalChallenges) {
        leaderboard.forEach((user, index) => { user.rank = index + 1; });
        if (leaderboard.length >= 3) {
            renderPodium(leaderboard.slice(0, 3));
            podiumSection.style.display = 'block';
        }
        tbody.innerHTML = leaderboard.map(user => rowHtml(user, totalChallenges)).join('');
    }

    function renderPodium(topThree) {
        const container = document.getElementById('podium-container');
        container.innerHTML = [topThree[1], topThree[0], topThree[2]].filter(Boolean).map(user => {
            const place = user.rank === 1 ? 'first' : user.rank === 2 ? 'second' : 'third';
            return `
                <div class="col-md-4 mb-3">
                    <div class="card podium-card ${place} text-center p-3">
                        <div class="podium-rank ${place}">${user.rank}</div>
                        <img src="https://github.com/${encodeURIComponent(user.username)}.png?size=160" alt=""
                             class="rounded-circle mx-auto mb-3" style="width: 80px; height: 80px; border: 3px solid white;">
                        <h5 class="mb-2">${escapeHtml(user.username)}</h5>
                        <p class="mb-2"><strong>${user.completed}</strong> completed</p>
                        <div class="mt-2">
                            <span class="badge bg-primary achievement-badge">Crate Pro</span>
                        </div>
                    </div>
                </div>`;
        }).join('');
    }

    function rowHtml(user, totalChallenges) {
        const badge = user.rank === 1 ? 'top-1' : user.rank <= 3 ? 'top-3' : user.rank <= 10 ? 'top-10' : 'other';
        const count = totalChallenges || user.total || 0;
        let indicators = '';
        for (let index = 0; index < count; index++) {
            const done = (user.challenges || [])[index] === true;
            indicators += `<span class="challenge-indicator ${done ? 'completed' : 'not-completed'}" title="Challenge ${index + 1}: ${done ? 'Completed' : 'Not completed'}">${done ? '✓' : '•'}</span>`;
        }
        const profile = `https://github.com/${encodeURIComponent(user.username)}`;
        return `
            <tr>
                <td class="text-center"><div class="rank-badge ${badge}">${user.rank}</div></td>
                <td>
                    <div class="d-flex align-items-center">
                        <img src="${profile}.png?size=80" class="avatar-small me-3" alt="">
                        <div>
                            <div class="fw-bold">${escapeHtml(user.username)}</div>
                            <div>
                                <a href="${profile}" target="_blank" rel="noopener" class="small text-muted text-decoration-none">
                                    <i class="bi bi-github"></i> View Profile
                                </a>
                            </div>
                        </div>
                    </div>
                </td>
                <td class="text-center">
                    <div class="fw-bold text-primary fs-5">${user.completed}</div>
                    <small class="text-muted">of ${count}</small>
                </td>
                <td><div style="line-height: 1.2;">${indicators}</div></td>
            </tr>`;
    }

    function showEmptyState() {
        loadingState.innerHTML = `
            <div class="text-center py-5">
                <i class="bi bi-trophy" style="font-size: 3rem; color: #6c757d;"></i>
                <h4 class="mt-3 text-muted">No Rankings Yet</h4>
                <p class="text-muted">Be the first to complete a challenge in this track!</p>
                <a href="/crates/${encodeURIComponent(page.crate)}" class="btn btn-primary">Browse the Track's Challenges</a>
            </div>`;
    }

    function showErrorState() {
        loadingState.innerHTML = `
            <div class="text-center py-5">
                <i class="bi bi-exclamation-triangle" style="font-size: 3rem; color: #dc3545;"></i>
                <h4 class="mt-3 text-danger">Error Loading Leaderboard</h4>
                <p class="text-muted">Failed to load data. Please try again.</p>
                <button class="btn btn-primary" id="retry-leaderboard">Retry</button>
            </div>`;
        document.getElementById('retry-leaderboard').addEventListener('click', () => window.location.reload());
    }

    load();
});
