// A challenge's scoreboard. The rows come from the server; this shows the
// dates in your time zone and refreshes the page.
'use strict';

document.addEventListener('DOMContentLoaded', () => {
    document.querySelectorAll('.local-date[data-date]').forEach(element => {
        const text = formatDate(element.dataset.date);
        if (text) element.textContent = text;
    });
    document.querySelectorAll('.local-time[data-date]').forEach(element => {
        element.textContent = formatTime(element.dataset.date);
    });

    document.getElementById('refresh-scoreboard').addEventListener('click', () => window.location.reload());

    document.querySelectorAll('.participant-row').forEach(row => {
        row.addEventListener('mouseenter', () => {
            row.style.transform = 'scale(1.02)';
            row.style.transition = 'all 0.2s ease';
        });
        row.addEventListener('mouseleave', () => {
            row.style.transform = 'scale(1)';
        });
    });
});
