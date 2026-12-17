const STORAGE_KEY = "currentSchedule";
const PERIOD_NAMES_KEY = "periodNames";
const REMOVED_KEY = "removedPeriods";

const WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const FULL_WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

function defaultSchedule() {
  return {
    about: {
      name: "Custom Schedule",
      startDate: "2026-01-01",
      endDate: "2027-12-31",
      inactiveDays: [],
    },
    routines: {
      "Routine 1": {
        officialName: "Routine 1",
        days: [0, 1, 2, 3, 4, 5, 6],
        events: [
          { rawPeriodName: "Event 1", name: "Event 1", startTime: "08:30", endTime: "09:20" },
          { rawPeriodName: "Event 2", name: "Event 2", startTime: "09:30", endTime: "10:20" },
        ],
      },
    },
  };
}

function dvhsSchedule() {
  return {
    about: {
      name: "Dougherty Valley High School",
      startDate: "2026-08-13",
      endDate: "2027-06-03",
      inactiveDays: [],
    },
    routines: {
      "Regular Monday": {
        days: [1],
        events: [
          { name: "A", startTime: "07:35", endTime: "08:25" },
          { name: "1", startTime: "08:30", endTime: "09:20" },
          { name: "2", startTime: "09:25", endTime: "10:15" },
          { name: "3", startTime: "10:25", endTime: "11:15" },
          { name: "4", startTime: "11:20", endTime: "12:15" },
          { name: "Lunch", startTime: "12:15", endTime: "12:50" },
          { name: "5", startTime: "12:55", endTime: "13:45" },
          { name: "6", startTime: "13:50", endTime: "14:40" },
        ],
      },
      "Regular": {
        days: [2, 5],
        events: [
          { name: "A", startTime: "07:35", endTime: "08:25" },
          { name: "1", startTime: "08:30", endTime: "09:20" },
          { name: "2", startTime: "09:25", endTime: "10:15" },
          { name: "Access", startTime: "10:20", endTime: "10:50" },
          { name: "3", startTime: "10:55", endTime: "11:45" },
          { name: "4", startTime: "11:50", endTime: "12:40" },
          { name: "Lunch", startTime: "12:40", endTime: "13:15" },
          { name: "5", startTime: "13:20", endTime: "14:10" },
          { name: "6", startTime: "14:15", endTime: "15:05" },
        ],
      },
      "Wednesday Block": {
        days: [3],
        events: [
          { name: "2", startTime: "09:15", endTime: "10:45" },
          { name: "Access", startTime: "10:50", endTime: "11:25" },
          { name: "4", startTime: "11:30", endTime: "13:00" },
          { name: "Lunch", startTime: "13:00", endTime: "13:35" },
          { name: "6", startTime: "13:40", endTime: "15:10" },
        ],
      },
      "Thursday Block": {
        days: [4],
        events: [
          { name: "A", startTime: "07:35", endTime: "08:25" },
          { name: "1", startTime: "08:30", endTime: "10:00" },
          { name: "3", startTime: "10:10", endTime: "11:40" },
          { name: "Access", startTime: "11:45", endTime: "12:20" },
          { name: "Lunch", startTime: "12:20", endTime: "12:55" },
          { name: "5", startTime: "13:00", endTime: "14:30" },
        ],
      },
    },
  };
}

function loadJson(key) {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

const params = new URLSearchParams(window.location.search);
const demoPreset = params.get("preset");

const state = {
  route: "home",
  schedule:
    demoPreset === "dvhs"
      ? dvhsSchedule()
      : demoPreset === "default"
        ? defaultSchedule()
        : demoPreset === "empty"
          ? null
          : loadJson(STORAGE_KEY),
  periodNames: loadJson(PERIOD_NAMES_KEY) || {},
  removedPeriods: loadJson(REMOVED_KEY) || [],
  currentRoutine: "",
};

if (state.schedule) {
  state.currentRoutine = Object.keys(state.schedule.routines)[0] || "";
}

function saveState() {
  if (state.schedule) localStorage.setItem(STORAGE_KEY, JSON.stringify(state.schedule));
  else localStorage.removeItem(STORAGE_KEY);
  localStorage.setItem(PERIOD_NAMES_KEY, JSON.stringify(state.periodNames));
  localStorage.setItem(REMOVED_KEY, JSON.stringify(state.removedPeriods));
}

function showToast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(showToast._t);
  showToast._t = setTimeout(() => el.classList.add("hidden"), 3000);
}

function getNow() {
  const demoDate = params.get("date");
  const demoTime = params.get("time");
  if (demoDate && demoTime) {
    return new Date(`${demoDate}T${demoTime}`);
  }
  return new Date();
}

function parseHhmmToSecs(hhmm) {
  const [h, m] = (hhmm || "00:00").split(":").map(Number);
  return (h || 0) * 3600 + (m || 0) * 60;
}

function formatSecs12h(secs) {
  const totalMins = Math.floor(secs / 60);
  let h = Math.floor(totalMins / 60) % 24;
  const m = totalMins % 60;
  const ampm = h >= 12 ? "PM" : "AM";
  h = h % 12 || 12;
  return `${h}:${String(m).padStart(2, "0")} ${ampm}`;
}

function formatCountdown(diff) {
  const s = Math.max(0, Math.floor(diff));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  if (hrs > 0) return `${hrs}:${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}

function ordinal(v) {
  const map = { "1": "1st", "2": "2nd", "3": "3rd", "4": "4th", "5": "5th", "6": "6th", "7": "7th", "8": "8th" };
  return map[v] || v;
}

function displayPeriodName(raw) {
  const custom = state.periodNames[raw];
  if (custom && custom.trim()) return custom.trim();
  return raw.length === 1 ? `${ordinal(raw)} period` : raw;
}

function findActiveRoutine(sched, date) {
  if (!sched) return null;
  const dow = date.getDay();
  for (const [name, r] of Object.entries(sched.routines)) {
    const days = r.days || r.activeDays || [];
    if (days.includes(dow)) return name;
  }
  return null;
}

function computeToday(now) {
  const rk = findActiveRoutine(state.schedule, now);
  if (!rk) {
    return { routineName: null, events: [], time: "", className: "No events for today.", timeRange: "", activeIdx: -1 };
  }
  const routine = state.schedule.routines[rk];
  const events = (routine.events || [])
    .filter((e) => !state.removedPeriods.includes(e.name))
    .map((e) => ({
      name: e.name,
      periodName: displayPeriodName(e.name),
      start: parseHhmmToSecs(e.startTime),
      end: parseHhmmToSecs(e.endTime),
    }))
    .sort((a, b) => a.start - b.start);

  const nowSecs = now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds();
  if (!events.length) {
    return { routineName: rk, events, time: "", className: "No events for today.", timeRange: "", activeIdx: -1 };
  }
  if (nowSecs < events[0].start) {
    return {
      routineName: rk,
      events,
      time: formatCountdown(events[0].start - nowSecs),
      className: `Until ${events[0].periodName}`,
      timeRange: "",
      activeIdx: -1,
    };
  }
  for (let i = 0; i < events.length; i++) {
    const ev = events[i];
    const next = events[i + 1];
    if (nowSecs >= ev.start && nowSecs <= ev.end) {
      if (next) {
        return {
          routineName: rk,
          events,
          time: formatCountdown(next.start - nowSecs),
          className: `Until ${next.periodName}`,
          timeRange: `${formatSecs12h(ev.start)} to ${formatSecs12h(ev.end)}`,
          activeIdx: i,
        };
      }
      return {
        routineName: rk,
        events,
        time: formatCountdown(ev.end - nowSecs),
        className: `End of ${ev.periodName}`,
        timeRange: `${formatSecs12h(ev.start)} to ${formatSecs12h(ev.end)}`,
        activeIdx: i,
      };
    }
    if (next && nowSecs > ev.end && nowSecs < next.start) {
      return {
        routineName: rk,
        events,
        time: formatCountdown(next.start - nowSecs),
        className: `Until ${next.periodName}`,
        timeRange: `${formatSecs12h(next.start)} to ${formatSecs12h(next.end)}`,
        activeIdx: -1,
      };
    }
  }
  return { routineName: rk, events, time: "", className: "All events are over!", timeRange: "", activeIdx: -1 };
}

function exportIcs() {
  if (!state.schedule) return;
  const lines = ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Scheduli//Web//EN"];
  const today = new Date().toISOString().slice(0, 10).replace(/-/g, "");
  for (const [rName, routine] of Object.entries(state.schedule.routines)) {
    for (const ev of routine.events || []) {
      const s = (ev.startTime || "08:00").replace(":", "") + "00";
      const e = (ev.endTime || "09:00").replace(":", "") + "00";
      lines.push("BEGIN:VEVENT", `SUMMARY:${displayPeriodName(ev.name)} (${rName})`, `DTSTART:${today}T${s}`, `DTEND:${today}T${e}`, "END:VEVENT");
    }
  }
  lines.push("END:VCALENDAR");
  const blob = new Blob([lines.join("\r\n")], { type: "text/calendar;charset=utf-8" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = `${(state.schedule.about.name || "scheduli").replace(/\s+/g, "_")}.ics`;
  a.click();
  showToast("Exported .ics calendar file.");
}

function aboutMarkup() {
  const checkSvg = `<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z"/></svg>`;
  const crossSvg = `<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 8V4m0 0h4M4 4l5 5m11-1V4m0 0h-4m4 0l-5 5M4 16v4m0 0h4m-4 0l5-5m11 5l-5-5m5 5v-4m0 4h-4"/></svg>`;
  const bellSvg = `<svg fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 17h5l-1.405-1.405A2.032 2.032 0 0118 14.158V11a6.002 6.002 0 00-4-5.659V5a2 2 0 10-4 0v.341C7.67 6.165 6 8.388 6 11v3.159c0 .538-.214 1.055-.595 1.436L4 17h5m6 0v1a3 3 0 11-6 0v-1m6 0H9"/></svg>`;

  return `
    <div class="next-container">
      <div class="about-card">
        <div class="about-hero">
          <div class="about-left">
            <img class="about-glass-logo" src="/mobile/scheduli-liquid-glass.png" alt="Scheduli liquid glass icon" />
            <h2 class="about-title">What is Scheduli?</h2>
            <p class="about-subtitle">
              Scheduli is an app to track complicated school schedules, even during the most chaotic days.
            </p>
            <div class="store-badges">
              <a href="https://apps.apple.com/us/app/scheduli/id6470429917?platform=iphone" target="_blank" rel="noopener">
                <img class="apple-img" src="/mobile/apple.svg" alt="Download on the App Store" />
              </a>
              <a href="https://play.google.com/store/apps/details?id=com.scheduli.schedulimobile" target="_blank" rel="noopener">
                <img class="play-img" src="/mobile/google-play-badge.png" alt="Get it on Google Play" />
              </a>
            </div>
          </div>
          <div class="about-phones">
            <img src="/mobile/home.png" alt="Scheduli Home Screen" />
            <img src="/mobile/schedule.png" alt="Scheduli Schedule Screen" />
          </div>
        </div>

        <hr class="about-divider" />

        <div class="features-grid">
          <div class="feature-card">
            <div class="feature-icon fi-indigo">${checkSvg}</div>
            <div>
              <h3>Fully Customizable Routines</h3>
              <p>Doesn't lock you in to one schedule, completely customizable and can be used for home, work, and school.</p>
            </div>
          </div>
          <div class="feature-card">
            <div class="feature-icon fi-wedgewood">${crossSvg}</div>
            <div>
              <h3>Cross-Platform Support</h3>
              <p>Available on iOS, Android, and even web to always stay on top of your schedule.</p>
            </div>
          </div>
          <div class="feature-card">
            <div class="feature-icon fi-green">${checkSvg}</div>
            <div>
              <h3>Real-Time Widgets</h3>
              <p>Countdown widgets on both iOS and Android to check the time remaining from your home or lock screen.</p>
            </div>
          </div>
          <div class="feature-card">
            <div class="feature-icon fi-blue">${bellSvg}</div>
            <div>
              <h3>Live Notifications</h3>
              <p>Notifications that display current event/progress to next event (Android exclusive).</p>
            </div>
          </div>
          <div class="feature-card">
            <div class="feature-icon fi-yellow">${checkSvg}</div>
            <div>
              <h3>School Presets</h3>
              <p>Schedule presets are available for schools and colleges, which are typically more accurate than competing apps.</p>
            </div>
          </div>
          <div class="feature-card">
            <div class="feature-icon fi-teal">${checkSvg}</div>
            <div>
              <h3>Offline-First Design</h3>
              <p>Does not require internet access to use core functionality.</p>
            </div>
          </div>
        </div>
      </div>
    </div>
  `;
}

function renderHome(root) {
  if (!state.schedule) {
    root.innerHTML = `
      <div class="next-container" style="margin-top:20px;">
        <div class="try-banner">
          If you want to try out the web version, create a schedule <a href="/create" data-route="create">here.</a>
        </div>
      </div>
      ${aboutMarkup()}
    `;
    bindInlineRoutes(root);
    return;
  }

  const now = getNow();
  const info = computeToday(now);

  root.innerHTML = `
    <div class="next-container">
      <div class="status-card">
        ${info.time ? `<h3 class="status-time">${escapeHtml(info.time)}</h3>` : ""}
        <h4 class="status-class">${escapeHtml(info.className)}</h4>
        ${info.timeRange ? `<h4 class="status-range">${escapeHtml(info.timeRange)}</h4>` : ""}
      </div>

      ${info.events.length ? `
        <div class="schedule-wrap">
          <h2 class="schedule-heading">Today's Schedule:</h2>
          <table class="schedule-table">
            <thead>
              <tr>
                <th>Event</th>
                <th>Start Time</th>
                <th>End Time</th>
              </tr>
            </thead>
            <tbody>
              ${info.events.map((ev, i) => `
                <tr class="${i === info.activeIdx ? "active-row" : ""}">
                  <td>${escapeHtml(ev.periodName)}</td>
                  <td>${formatSecs12h(ev.start)}</td>
                  <td>${formatSecs12h(ev.end)}</td>
                </tr>`).join("")}
            </tbody>
          </table>
        </div>
      ` : ""}
    </div>
  `;
}

const SVG_IMPORT = `<svg viewBox="0 0 512 512" fill="currentColor"><path d="M128 64c0-35.3 28.7-64 64-64H352V128c0 17.7 14.3 32 32 32H512V448c0 35.3-28.7 64-64 64H192c-35.3 0-64-28.7-64-64V336H302.1l-39 39c-9.4 9.4-9.4 24.6 0 33.9s24.6 9.4 33.9 0l80-80c9.4-9.4 9.4-24.6 0-33.9l-80-80c-9.4-9.4-24.6-9.4-33.9 0s-9.4 24.6 0 33.9l39 39H128V64zm0 224v48H24c-13.3 0-24-10.7-24-24s10.7-24 24-24H128zM512 128H384V0L512 128z"/></svg>`;
const SVG_EXPORT = `<svg viewBox="0 0 576 512" fill="currentColor"><path d="M0 64C0 28.7 28.7 0 64 0H224V128c0 17.7 14.3 32 32 32H384V288H216c-13.3 0-24 10.7-24 24s10.7 24 24 24H384V448c0 35.3-28.7 64-64 64H64c-35.3 0-64-28.7-64-64V64zM384 336V288H494.1l-39-39c-9.4-9.4-9.4-24.6 0-33.9s24.6-9.4 33.9 0l80 80c9.4 9.4 9.4 24.6 0 33.9l-80 80c-9.4 9.4-24.6 9.4-33.9 0s-9.4-24.6 0-33.9l39-39H384zm0-208H256V0L384 128z"/></svg>`;
const SVG_TRASH = `<svg viewBox="0 0 448 512" fill="currentColor"><path d="M135.2 17.7L128 32H32C14.3 32 0 46.3 0 64S14.3 96 32 96H416c17.7 0 32-14.3 32-32s-14.3-32-32-32H320l-7.2-14.3C307.4 6.8 296.3 0 284.2 0H163.8c-12.1 0-23.2 6.8-28.6 17.7zM416 128H32L53.2 467c1.6 25.3 22.6 45 47.9 45H346.9c25.3 0 46.3-19.7 47.9-45L416 128z"/></svg>`;
const SVG_PLUS = `<svg viewBox="0 0 448 512" fill="currentColor"><path d="M256 80c0-17.7-14.3-32-32-32s-32 14.3-32 32V224H48c-17.7 0-32 14.3-32 32s14.3 32 32 32H192V432c0 17.7 14.3 32 32 32s32-14.3 32-32V288H400c17.7 0 32-14.3 32-32s-14.3-32-32-32H256V80z"/></svg>`;
const SVG_XMARK = `<svg viewBox="0 0 384 512" fill="currentColor"><path d="M342.6 150.6c12.5-12.5 12.5-32.8 0-45.3s-32.8-12.5-45.3 0L192 210.7 86.6 105.4c-12.5-12.5-32.8-12.5-45.3 0s-12.5 32.8 0 45.3L146.7 256 41.4 361.4c-12.5 12.5-12.5 32.8 0 45.3s32.8 12.5 45.3 0L192 301.3 297.4 406.6c12.5 12.5 32.8 12.5 45.3 0s12.5-32.8 0-45.3L237.3 256 342.6 150.6z"/></svg>`;

function formatRoutineDayLabel(day) {
  if (typeof day === "number" || (typeof day === "string" && /^[0-6]$/.test(day))) {
    return FULL_WEEKDAYS[Number(day)] || String(day);
  }
  if (Array.isArray(day)) return `${day[0]} to ${day[1]}`;
  return String(day);
}

function sortRoutineEvents(events) {
  events.sort((a, b) => parseHhmmToSecs(a.startTime) - parseHhmmToSecs(b.startTime));
}

function openModal(html, onBind) {
  closeModal();
  const backdrop = document.createElement("div");
  backdrop.className = "modal-backdrop";
  backdrop.id = "scheduli-modal";
  backdrop.innerHTML = `<div class="modal-panel">${html}</div>`;
  backdrop.addEventListener("click", (e) => {
    if (e.target === backdrop) closeModal();
  });
  document.body.appendChild(backdrop);
  if (onBind) onBind(backdrop);
}

function closeModal() {
  const existing = document.getElementById("scheduli-modal");
  if (existing) existing.remove();
}

function renderCreate(root) {
  if (!state.schedule) {
    state.schedule = defaultSchedule();
    state.currentRoutine = "Routine 1";
    saveState();
  }
  if (!Array.isArray(state.schedule.about.inactiveDays)) {
    state.schedule.about.inactiveDays = [];
  }
  const routineNames = Object.keys(state.schedule.routines);
  if (!state.schedule.routines[state.currentRoutine]) {
    state.currentRoutine = routineNames[0] || "";
  }
  const routine = state.schedule.routines[state.currentRoutine];
  const officialRoutineName = (routine && routine.officialName) || state.currentRoutine;
  const isSchoolPreset = (state.schedule.about.name || "").includes("School Schedule");

  root.innerHTML = `
    <div class="next-container">
      <div class="create-card">
        <div class="create-header-row">
          <h2 class="create-h2">General Information</h2>
          <div class="create-actions">
            <button type="button" class="create-action-btn" id="btn-open-import">
              ${SVG_IMPORT}
              <span>Import</span>
            </button>
            <button type="button" class="create-action-btn" id="btn-export-ics">
              ${SVG_EXPORT}
              <span>Export .ics</span>
            </button>
            <button type="button" class="create-action-btn danger" id="btn-reset">
              ${SVG_TRASH}
              <span>Reset Schedule</span>
            </button>
          </div>
        </div>

        <div class="create-info-grid">
          <div>
            <label class="create-field-label" for="sched-name">Name</label>
            <input id="sched-name" class="create-input" maxLength="32" value="${escapeAttr(state.schedule.about.name)}" />
          </div>
          <div>
            <label class="create-field-label" for="sched-start">Start Date</label>
            <input id="sched-start" type="date" class="create-input" value="${escapeAttr(state.schedule.about.startDate)}" />
          </div>
          <div>
            <label class="create-field-label" for="sched-end">End Date</label>
            <input id="sched-end" type="date" class="create-input" value="${escapeAttr(state.schedule.about.endDate)}" />
          </div>
        </div>

        <div class="inactive-days-box">
          <h3 class="inactive-days-title">Inactive Days:</h3>
          <div class="inactive-days-list">
            ${(state.schedule.about.inactiveDays || []).map((item, idx) => `
              <div class="inactive-day-chip">
                <div>
                  <h4>${escapeHtml(item.description || "Inactive Day")}</h4>
                  <div class="inactive-day-date">${escapeHtml(Array.isArray(item.days) ? `${item.days[0]} to ${item.days[1]}` : item.days)}</div>
                </div>
                <button type="button" class="icon-x-btn" data-del-inactive="${idx}" aria-label="Remove inactive day">${SVG_XMARK}</button>
              </div>
            `).join("")}
            <button type="button" class="square-plus-btn" id="btn-add-inactive" aria-label="Add inactive day">
              ${SVG_PLUS}
            </button>
          </div>
        </div>
      </div>

      <section class="create-section">
        <div class="routines-top">
          <h2 class="create-h2">Routines</h2>
          <div class="routines-bar">
            ${routineNames.map((rn) => {
              const rName = state.schedule.routines[rn].officialName || rn;
              const selected = rn === state.currentRoutine;
              return `
                <div class="routine-pill ${selected ? "selected" : ""}" data-select-routine="${escapeAttr(rn)}">
                  <span>${escapeHtml(rName)}</span>
                  <button type="button" class="icon-x-btn" data-del-routine="${escapeAttr(rn)}" aria-label="Remove routine">${SVG_XMARK}</button>
                </div>
              `;
            }).join("")}
            <button type="button" class="plus-pill-btn" id="btn-add-routine" aria-label="Create Routine">
              ${SVG_PLUS}
            </button>
          </div>
        </div>

        <hr class="create-hr" />

        ${isSchoolPreset ? `
          <div class="event-editor">
            <h3 class="event-editor-title" style="font-weight:400;">
              Since you used a school preset, use the
              <a href="/settings" data-route="settings" style="color:#1d4ed8;text-decoration:none;font-weight:500;">Settings page</a>
              to customize period names and remove periods.
            </h3>
          </div>
        ` : routine ? `
          <div class="event-editor">
            <div>
              <h3 class="event-editor-title">${escapeHtml(officialRoutineName)}'s Events</h3>
            </div>

            <div class="active-days-box">
              <h4 class="active-days-title">Active Days for ${escapeHtml(officialRoutineName)}</h4>
              <div class="active-days-list">
                ${(routine.days || []).map((d, dIdx) => `
                  <div class="active-day-pill">
                    <span>${escapeHtml(formatRoutineDayLabel(d))}</span>
                    <button type="button" class="icon-x-btn" data-del-active-day="${dIdx}" aria-label="Remove active day">${SVG_XMARK}</button>
                  </div>
                `).join("")}
                <button type="button" class="plus-pill-btn" id="btn-add-active-day" aria-label="Add active day">
                  ${SVG_PLUS}
                </button>
              </div>
            </div>

            ${(routine.events || []).map((ev, idx) => `
              <div class="event-card-outer" data-ev-idx="${idx}">
                <div class="shadow-xl">
                  <div class="flex">
                    <div class="event-name-col">
                      <label class="create-field-label">Name:</label>
                      <input class="create-input" data-field="name" maxLength="32" value="${escapeAttr(ev.name)}" />
                    </div>
                    <button type="button" class="icon-x-btn" data-del-ev="${idx}" aria-label="Delete event">${SVG_XMARK}</button>
                  </div>

                  <div class="event-times-grid">
                    <div>
                      <label class="create-field-label">Start Time:</label>
                      <input class="create-input" type="time" data-field="startTime" value="${escapeAttr(ev.startTime)}" />
                    </div>
                    <div>
                      <label class="create-field-label">End Time:</label>
                      <input class="create-input" type="time" data-field="endTime" value="${escapeAttr(ev.endTime)}" />
                    </div>
                  </div>
                </div>
              </div>
            `).join("")}

            <div class="add-event-wrap">
              <div>
                <button type="button" class="add-event-btn" id="btn-add-event">
                  ${SVG_PLUS}
                  Add Event
                </button>
              </div>
            </div>
          </div>
        ` : `
          <div class="event-editor">
            <h3 class="event-editor-title">No Routine Selected.</h3>
          </div>
        `}
      </section>
    </div>
  `;

  bindInlineRoutes(root);

  // Import Modal
  root.querySelector("#btn-open-import").onclick = () => {
    openModal(`
      <h3>Import Schedule</h3>
      <p style="margin:0 0 16px;color:#374151;font-size:14px;">Choose a school preset or reset to the default custom schedule.</p>
      <div style="display:flex;flex-direction:column;gap:10px;">
        <button type="button" class="create-action-btn" id="modal-import-dvhs" style="justify-content:center;">Dougherty Valley High School</button>
        <button type="button" class="create-action-btn" id="modal-import-default" style="justify-content:center;">Default Custom Schedule</button>
      </div>
      <div class="modal-actions">
        <button type="button" class="btn" id="modal-cancel">Cancel</button>
      </div>
    `, (modal) => {
      modal.querySelector("#modal-import-dvhs").onclick = () => {
        state.schedule = dvhsSchedule();
        state.currentRoutine = Object.keys(state.schedule.routines)[0];
        state.periodNames = {};
        state.removedPeriods = [];
        saveState();
        closeModal();
        showToast("Imported Dougherty Valley High School schedule.");
        render();
      };
      modal.querySelector("#modal-import-default").onclick = () => {
        state.schedule = defaultSchedule();
        state.currentRoutine = Object.keys(state.schedule.routines)[0];
        state.periodNames = {};
        state.removedPeriods = [];
        saveState();
        closeModal();
        showToast("Imported Default Schedule.");
        render();
      };
      modal.querySelector("#modal-cancel").onclick = closeModal;
    });
  };

  root.querySelector("#btn-export-ics").onclick = exportIcs;

  root.querySelector("#btn-reset").onclick = () => {
    if (!confirm("Are you sure that you want to reset your entire schedule?")) return;
    state.schedule = defaultSchedule();
    state.currentRoutine = "Routine 1";
    state.periodNames = {};
    state.removedPeriods = [];
    saveState();
    showToast("Schedule reset to default.");
    render();
  };

  root.querySelector("#sched-name").oninput = (e) => { state.schedule.about.name = e.target.value; saveState(); };
  root.querySelector("#sched-start").oninput = (e) => { state.schedule.about.startDate = e.target.value; saveState(); };
  root.querySelector("#sched-end").oninput = (e) => { state.schedule.about.endDate = e.target.value; saveState(); };

  // Inactive days
  root.querySelectorAll("[data-del-inactive]").forEach((btn) => {
    btn.onclick = () => {
      state.schedule.about.inactiveDays.splice(Number(btn.dataset.delInactive), 1);
      saveState();
      render();
    };
  });

  root.querySelector("#btn-add-inactive").onclick = () => {
    openModal(`
      <h3>Add Inactive Day</h3>
      <div style="display:flex;flex-direction:column;gap:12px;">
        <div>
          <label class="create-field-label" style="font-size:15px;">Description</label>
          <input id="inact-desc" class="create-input" placeholder="e.g. Winter Break" />
        </div>
        <div>
          <label class="create-field-label" style="font-size:15px;">Date</label>
          <input id="inact-start" type="date" class="create-input" />
        </div>
        <div>
          <label class="create-field-label" style="font-size:15px;">End Date (optional, for range)</label>
          <input id="inact-end" type="date" class="create-input" />
        </div>
      </div>
      <div class="modal-actions">
        <button type="button" class="btn" id="modal-cancel">Cancel</button>
        <button type="button" class="btn btn-primary" id="modal-save">Add</button>
      </div>
    `, (modal) => {
      modal.querySelector("#modal-cancel").onclick = closeModal;
      modal.querySelector("#modal-save").onclick = () => {
        const desc = modal.querySelector("#inact-desc").value.trim() || "Inactive Day";
        const start = modal.querySelector("#inact-start").value;
        const end = modal.querySelector("#inact-end").value;
        if (!start) return;
        state.schedule.about.inactiveDays.push({
          description: desc,
          days: end && end !== start ? [start, end] : start,
        });
        saveState();
        closeModal();
        render();
      };
    });
  };

  // Routines selection & removal
  root.querySelectorAll("[data-select-routine]").forEach((pill) => {
    pill.onclick = (e) => {
      if (e.target.closest("[data-del-routine]")) return;
      state.currentRoutine = pill.dataset.selectRoutine;
      render();
    };
  });

  root.querySelectorAll("[data-del-routine]").forEach((btn) => {
    btn.onclick = (e) => {
      e.stopPropagation();
      if (Object.keys(state.schedule.routines).length <= 1) {
        alert("You must have at least one routine.");
        return;
      }
      delete state.schedule.routines[btn.dataset.delRoutine];
      state.currentRoutine = Object.keys(state.schedule.routines)[0];
      saveState();
      render();
    };
  });

  root.querySelector("#btn-add-routine").onclick = () => {
    const entered = prompt("Please enter a routine name:");
    if (!entered || !entered.trim()) return;
    const name = entered.trim();
    state.schedule.routines[name] = {
      officialName: name,
      days: [1, 2, 3],
      events: [{ rawPeriodName: "New Event!!", name: "New Event!!", startTime: "08:40", endTime: "08:45" }],
    };
    state.currentRoutine = name;
    saveState();
    render();
  };

  if (routine && !isSchoolPreset) {
    root.querySelectorAll("[data-del-active-day]").forEach((btn) => {
      btn.onclick = () => {
        routine.days.splice(Number(btn.dataset.delActiveDay), 1);
        saveState();
        render();
      };
    });

    root.querySelector("#btn-add-active-day").onclick = () => {
      openModal(`
        <h3>Add Active Day</h3>
        <div style="display:flex;flex-direction:column;gap:12px;">
          <div>
            <label class="create-field-label" style="font-size:15px;">Day of Week</label>
            <select id="active-weekday" class="create-input">
              ${FULL_WEEKDAYS.map((w, i) => `<option value="${i}">${w}</option>`).join("")}
            </select>
          </div>
          <div>
            <label class="create-field-label" style="font-size:15px;">Or Specific Date (optional)</label>
            <input id="active-date" type="date" class="create-input" />
          </div>
        </div>
        <div class="modal-actions">
          <button type="button" class="btn" id="modal-cancel">Cancel</button>
          <button type="button" class="btn btn-primary" id="modal-save">Add</button>
        </div>
      `, (modal) => {
        modal.querySelector("#modal-cancel").onclick = closeModal;
        modal.querySelector("#modal-save").onclick = () => {
          const specDate = modal.querySelector("#active-date").value;
          const val = specDate || Number(modal.querySelector("#active-weekday").value);
          if (!routine.days) routine.days = [];
          if (!routine.days.includes(val)) routine.days.push(val);
          saveState();
          closeModal();
          render();
        };
      });
    };

    root.querySelectorAll(".event-card-outer").forEach((card) => {
      const idx = Number(card.dataset.evIdx);
      card.querySelectorAll("input").forEach((inp) => {
        const update = () => {
          routine.events[idx][inp.dataset.field] = inp.value;
          if (inp.dataset.field === "name") {
            routine.events[idx].rawPeriodName = inp.value;
          }
          saveState();
        };
        inp.oninput = update;
        inp.onchange = update;
      });
    });

    root.querySelectorAll("[data-del-ev]").forEach((btn) => {
      btn.onclick = () => {
        if (routine.events.length <= 1) {
          alert("You must have at least one event.");
          return;
        }
        routine.events.splice(Number(btn.dataset.delEv), 1);
        saveState();
        render();
      };
    });

    root.querySelector("#btn-add-event").onclick = () => {
      const entered = prompt("Please enter an event name:");
      if (!entered || !entered.trim()) return;
      routine.events.push({
        rawPeriodName: entered.trim(),
        name: entered.trim(),
        startTime: "08:40",
        endTime: "08:45",
      });
      sortRoutineEvents(routine.events);
      saveState();
      render();
    };
  }
}

function renderSettings(root) {
  if (!state.schedule) {
    state.schedule = dvhsSchedule();
    saveState();
  }
  const allPeriods = new Set();
  for (const r of Object.values(state.schedule.routines)) {
    for (const ev of r.events || []) allPeriods.add(ev.name);
  }
  const periods = [...allPeriods];

  root.innerHTML = `
    <div class="next-container">
      <section class="panel-card">
        <h2 class="panel-title">Period Names & Visibility</h2>
        <p style="margin-top:0;color:#374151;">Customize display names or hide periods you don't have (such as A Period or Lunch).</p>
        ${periods.map((p) => {
          const hidden = state.removedPeriods.includes(p);
          return `
            <div class="setting-row">
              <div style="flex:1;">
                <label style="font-size:12px;font-weight:600;color:var(--w700);display:block;margin-bottom:4px;">${escapeHtml(p)}</label>
                <input data-rename-period="${escapeAttr(p)}" value="${escapeAttr(state.periodNames[p] || "")}" placeholder="${escapeAttr(displayPeriodName(p))}" style="width:100%;padding:8px 10px;border-radius:8px;border:2px solid var(--w300);background:var(--w50);font-family:inherit;" />
              </div>
              <button class="btn ${hidden ? "btn-danger" : ""}" data-toggle-period="${escapeAttr(p)}">${hidden ? "Hidden" : "Visible"}</button>
            </div>`;
        }).join("")}
      </section>
    </div>
  `;

  root.querySelectorAll("[data-rename-period]").forEach((inp) => {
    inp.oninput = () => { state.periodNames[inp.dataset.renamePeriod] = inp.value; saveState(); };
  });
  root.querySelectorAll("[data-toggle-period]").forEach((btn) => {
    btn.onclick = () => {
      const p = btn.dataset.togglePeriod;
      const idx = state.removedPeriods.indexOf(p);
      if (idx >= 0) state.removedPeriods.splice(idx, 1);
      else state.removedPeriods.push(p);
      saveState();
      render();
    };
  });
}

function renderSecondary(root, title, paragraphs) {
  root.innerHTML = `
    <div class="next-container">
      <section class="panel-card">
        <h2 class="panel-title">${escapeHtml(title)}</h2>
        ${paragraphs.map((p) => `<p style="font-size:16px;line-height:1.7;color:#1f2937;">${p}</p>`).join("")}
      </section>
    </div>
  `;
}

function escapeHtml(str) {
  return String(str ?? "").replace(/[&<>"']/g, (m) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[m]));
}

function escapeAttr(str) { return escapeHtml(str); }

function bindInlineRoutes(container) {
  container.querySelectorAll("[data-route]").forEach((el) => {
    el.addEventListener("click", (e) => {
      e.preventDefault();
      navigate(el.dataset.route);
    });
  });
}

function navigate(route) {
  state.route = route;
  document.getElementById("mobile-menu").classList.add("hidden");
  const qs = window.location.search;
  window.history.pushState({}, "", (route === "home" ? "/" : `/${route}`) + qs);
  render();
}

function render() {
  const day = getNow().getDate();
  const dayIcon = document.getElementById("nav-day-icon");
  if (dayIcon) dayIcon.src = `/dynamic/scheduli${day}.png`;

  document.querySelectorAll(".nav-icon-link").forEach((a) => {
    a.classList.toggle("active", a.dataset.route === state.route);
  });

  const root = document.getElementById("page-root");
  switch (state.route) {
    case "home": renderHome(root); break;
    case "about": root.innerHTML = aboutMarkup(); break;
    case "create": renderCreate(root); break;
    case "settings": renderSettings(root); break;
    case "credits":
      renderSecondary(root, "Credits", [
        "Created by Dominic Seung. Rewritten into a unified Rust + GPUI monorepo for desktop, web, iOS, and Android.",
        "Typography: Poppins (Google Fonts). Icons: FontAwesome 6 & Heroicons.",
      ]);
      break;
    case "feedback":
      renderSecondary(root, "Feedback", [
        "Found a bell-schedule update or have a feature request? Open an issue or pull request on the Scheduli GitHub repository.",
      ]);
      break;
    case "privacy":
      renderSecondary(root, "Privacy Policy", [
        "Scheduli stores your schedules, custom period names, and settings locally in your browser (<code>localStorage</code>) and on-device. No personal schedule data is sent to external servers.",
      ]);
      break;
    default: renderHome(root); break;
  }
}

document.querySelectorAll("[data-route]").forEach((el) => {
  el.addEventListener("click", (e) => {
    e.preventDefault();
    navigate(el.dataset.route);
  });
});

document.getElementById("hamburger-btn").addEventListener("click", () => {
  document.getElementById("mobile-menu").classList.toggle("hidden");
});

const initialPath = window.location.pathname.replace(/^\/+|\/+$/g, "");
if (["home", "about", "create", "settings", "credits", "feedback", "privacy"].includes(initialPath)) {
  state.route = initialPath;
}

render();
setInterval(() => {
  if (state.route === "home" && state.schedule) renderHome(document.getElementById("page-root"));
}, 1000);
