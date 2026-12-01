// The home page: filtering and sorting the challenges, coloring them by your
// progress, and the crate tracks tab.
'use strict';

document.addEventListener('DOMContentLoaded', () => {
    const challengeItems = Array.from(document.querySelectorAll('.challenge-item'));
    const challengesContainer = document.getElementById('classic-challenges-container');
    const filterButtons = document.querySelectorAll('[id^="filter-"]');
    const sortSelect = document.getElementById('sort-select');
    const difficultyOrder = { beginner: 1, intermediate: 2, advanced: 3 };

    // Called by the profile script with the results of /api/refresh-attempts.
    window.updateChallengeDisplay = data => {
        challengeItems.forEach(item => {
            item.dataset.attempted = 'false';
            item.querySelector('.card').classList.remove('attempted-challenge', 'attempted-challenge-full', 'attempted-challenge-partial');
        });
        Object.keys(data.attemptedIds || {}).forEach(id => {
            const item = challengesContainer.querySelector(`.challenge-item[data-id="${CSS.escape(id)}"]`);
            if (!item) return;
            item.dataset.attempted = 'true';
            const score = (data.scores || {})[id];
            const card = item.querySelector('.card');
            if (score === 100) {
                card.classList.add('attempted-challenge-full');
            } else if (score >= 40) {
                card.classList.add('attempted-challenge-partial');
            } else {
                card.classList.add('attempted-challenge');
            }
        });
    };

    function sortChallenges(order) {
        const sorted = challengeItems.slice().sort((a, b) => {
            const idA = Number(a.dataset.id);
            const idB = Number(b.dataset.id);
            if (order === 'id-asc') return idA - idB;
            if (order === 'id-desc') return idB - idA;
            const difficultyA = difficultyOrder[a.dataset.difficulty.toLowerCase()] || 9;
            const difficultyB = difficultyOrder[b.dataset.difficulty.toLowerCase()] || 9;
            return difficultyA - difficultyB || idA - idB;
        });
        sorted.forEach(item => challengesContainer.appendChild(item));
    }

    filterButtons.forEach(button => {
        button.addEventListener('click', () => {
            const filter = button.id.replace('filter-', '');
            filterButtons.forEach(other => other.classList.remove('active'));
            button.classList.add('active');
            challengeItems.forEach(item => {
                const matches = filter === 'all' || item.dataset.difficulty.toLowerCase() === filter;
                item.style.display = matches ? '' : 'none';
            });
        });
    });

    sortSelect.addEventListener('change', () => sortChallenges(sortSelect.value));
    sortChallenges('difficulty');

    document.querySelectorAll('.hover-shadow').forEach(card => {
        card.addEventListener('mouseenter', () => {
            card.classList.add('shadow');
            card.style.transform = 'translateY(-5px)';
            card.style.transition = 'all 0.3s ease';
        });
        card.addEventListener('mouseleave', () => {
            card.classList.remove('shadow');
            card.style.transform = 'translateY(0)';
        });
    });

    // Crate tracks
    const packageFilterButtons = document.querySelectorAll('[id^="package-filter-"]');
    const packagesContainer = document.getElementById('packages-container');
    const packageSortSelect = document.getElementById('package-sort-select');

    packageFilterButtons.forEach(button => {
        button.addEventListener('click', () => {
            const filter = button.id.replace('package-filter-', '');
            packageFilterButtons.forEach(other => other.classList.remove('active'));
            button.classList.add('active');
            packagesContainer.querySelectorAll('.package-card').forEach(card => {
                const matches = filter === 'all' || card.dataset.category === filter;
                card.parentElement.style.display = matches ? '' : 'none';
            });
        });
    });

    packageSortSelect.addEventListener('change', () => {
        const order = packageSortSelect.value;
        Array.from(packagesContainer.children).sort((a, b) => {
            const cardA = a.querySelector('.package-card');
            const cardB = b.querySelector('.package-card');
            if (order === 'name') return cardA.dataset.name.localeCompare(cardB.dataset.name);
            return Number(cardB.dataset.popularity) - Number(cardA.dataset.popularity);
        }).forEach(column => packagesContainer.appendChild(column));
    });

    // The first time someone sees the crate tab, point it out, and explain it
    // when they open it.
    const packageTab = document.getElementById('package-tab');
    const tipsModalElement = document.getElementById('packageTipsModal');
    const hasSeenTips = localStorage.getItem('hasSeenPackageTips') === 'true';
    let tooltip = null;
    if (!hasSeenTips) {
        // On the tab's list item: the button itself gets Bootstrap's Tab, and
        // an element can only carry one Bootstrap component.
        tooltip = new bootstrap.Tooltip(packageTab.parentElement, {
            title: packageTab.dataset.bsTitle,
            placement: 'top',
            customClass: 'package-tooltip',
        });
        setTimeout(() => {
            tooltip.show();
            setTimeout(() => tooltip && tooltip.hide(), 3000);
        }, 1000);
    }
    packageTab.addEventListener('click', () => {
        if (tooltip) {
            tooltip.dispose();
            tooltip = null;
        }
        if (localStorage.getItem('hasSeenPackageTips') !== 'true') {
            setTimeout(() => bootstrap.Modal.getOrCreateInstance(tipsModalElement).show(), 300);
        }
    });
    tipsModalElement.addEventListener('hidden.bs.modal', () => {
        // Shown once either way; the checkbox is there for those who want to be sure.
        localStorage.setItem('hasSeenPackageTips', 'true');
    });

    // Open the crate tab when the page is linked as /#crates.
    if (window.location.hash === '#crates') {
        bootstrap.Tab.getOrCreateInstance(packageTab).show();
    }
});

// The star count next to the Star button, cached for a day. While the
// repository can't be reached (or is private), only the button shows.
(function () {
    const element = document.getElementById('gh-star-count');
    if (!element) return;
    const key = 'gh-stars:rust-interview-practice';
    const show = text => {
        element.textContent = text;
        element.classList.remove('d-none');
    };
    try {
        const cached = JSON.parse(localStorage.getItem(key) || 'null');
        if (cached && Date.now() - cached.at < 86400000) {
            show(cached.text);
            return;
        }
    } catch (error) {
        // Ignore a damaged cache entry.
    }
    fetch('https://api.github.com/repos/RezaSi/rust-interview-practice')
        .then(response => (response.ok ? response.json() : Promise.reject(response.status)))
        .then(data => {
            if (typeof data.stargazers_count !== 'number') return;
            const text = data.stargazers_count.toLocaleString('en-US');
            show(text);
            try {
                localStorage.setItem(key, JSON.stringify({ text, at: Date.now() }));
            } catch (error) {
                // Storage full or disabled; the count just isn't cached.
            }
        })
        .catch(() => {});
})();
