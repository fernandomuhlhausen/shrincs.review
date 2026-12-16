// Live client-side countdown and rolling Tuesday 9:00 AM ET timer for / and /prizes/. The time left is written into
// [data-prize-remaining] as "6d 21h remaining", or with the element's own data-prize-suffix ("left in this round").
(() => {
  const root = document.querySelector("[data-prize-cycle]");
  const remEl = root && root.querySelector("[data-prize-remaining]");
  const barEl = root && root.querySelector("[data-prize-progress]");
  const stateEl = root && root.querySelector("[data-prize-cycle-label]");
  if (!root || !remEl) return;

  const baseStart = Number(root.getAttribute("data-cycle-start"));
  const baseEnd = Number(root.getAttribute("data-cycle-end"));
  if (!Number.isFinite(baseStart) || !Number.isFinite(baseEnd) || baseEnd <= baseStart) return;

  // Prize weeks end on Tuesday at 9:00 AM New York time, so a week is 167 or 169 hours across a DST change. Step
  // whole weeks in New York wall time, as the server does (site/src/lib/prizes.ts), not fixed 168-hour blocks.
  // A browser without time zone data throws on America/New_York: fall back to fixed 168-hour weeks (at worst an hour
  // off across a DST change) rather than leave the countdown frozen.
  let NY = null;
  try {
    NY = new Intl.DateTimeFormat("en-US", {
      timeZone: "America/New_York", year: "numeric", month: "2-digit", day: "2-digit",
      hour: "2-digit", minute: "2-digit", second: "2-digit", hourCycle: "h23",
    });
  } catch {
    NY = null;
  }
  function wallUtc(ms) {
    const m = {};
    for (const p of NY.formatToParts(new Date(ms))) if (p.type !== "literal") m[p.type] = Number(p.value);
    return Date.UTC(m.year, m.month - 1, m.day, m.hour, m.minute, m.second);
  }
  function nextWeek(ms) {
    if (!NY) return ms + 7 * 24 * 3_600_000;
    const target = wallUtc(ms) + 7 * 24 * 3_600_000;
    let guess = ms + 7 * 24 * 3_600_000;
    for (let i = 0; i < 2; i++) guess += target - wallUtc(guess);
    return guess;
  }
  const suffix = remEl.getAttribute("data-prize-suffix") || "remaining";

  function fmtDuration(ms) {
    const clamped = Math.max(0, ms);
    const totalMinutes = Math.floor(clamped / 60_000);
    const days = Math.floor(totalMinutes / (24 * 60));
    const hours = Math.floor((totalMinutes % (24 * 60)) / 60);
    const minutes = totalMinutes % 60;
    if (days > 0) return `${days}d ${hours}h`;
    if (hours > 0) return `${hours}h ${minutes}m`;
    return `${Math.max(1, minutes)}m`;
  }

  function tick() {
    const now = Date.now();
    if (now < baseStart) {
      remEl.textContent = `Starts in ${fmtDuration(baseStart - now)}`;
      if (barEl) barEl.setAttribute("width", "2");
      if (stateEl) stateEl.textContent = "Upcoming prize week:";
      return;
    }
    let start = baseStart;
    let end = baseEnd;
    for (let i = 0; now >= end && i < 520; i++) {
      start = end;
      end = nextWeek(end);
    }
    if (stateEl) stateEl.textContent = "Current prize week:";
    remEl.textContent = `${fmtDuration(end - now)} ${suffix}`;
    if (barEl) {
      const pct = Math.max(0, Math.min(1, (now - start) / Math.max(1, end - start)));
      barEl.setAttribute("width", String(Math.max(2, Math.round(pct * 168))));
    }
  }

  tick();
  setInterval(tick, 30_000);
})();
