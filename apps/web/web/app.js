const STORAGE_KEY = "scheduli_web_schedule_v1";
const PERIOD_NAMES_KEY = "scheduli_web_period_names_v1";
const REMOVED_KEY = "scheduli_web_removed_v1";

const WEEKDAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

function defaultSchedule() {
  return {
    about: {
      name: "My Schedule",
      startDate: "2026-01-01",
      endDate: "2027-12-31",
      inactiveDays: [],
    },
    routines: {
      "Routine 1": {
        activeDays: [1, 2, 3, 4, 5],
        events: [
          { name: "Event 1", startTime: "08:30", endTime: "09:20" },
          { name: "Event 2", startTime: "09:30", endTime: "10:20" },
        ],
      },
    },
  };
}

function dvhsFallbackSchedule() {
  return {
    about: {
      name: "Dougherty Valley High School",
      startDate: "2026-08-13",
      endDate: "2027-06-03",
      inactiveDays: [],
    },
    routines: {
      "Regular Monday": {
        activeDays: [1],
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
        activeDays: [2, 5],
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
        activeDays: [3],
        events: [
          { name: "2", startTime: "09:15", endTime: "10:45" },
          { name: "Access", startTime: "10:50", endTime: "11:25" },
          { name: "4", startTime: "11:30", endTime: "13:00" },
          { name: "Lunch", startTime: "13:00", endTime: "13:35" },
          { name: "6", startTime: "13:40", endTime: "15:10" },
        ],
      },
      "Thursday Block": {
        activeDays: [4],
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

const state = {
  route: "home",
  schedule: loadJson(STORAGE_KEY) || dvhsFallbackSchedule(),
  periodNames: loadJson(PERIOD_NAMES_KEY) || {},
  removedPeriods: loadJson(REMOVED_KEY) || [],
  currentRoutine: "",
};
state.currentRoutine = Object.keys(state.schedule.routines)[0] || "";

function loadJson(key) {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

function saveState() {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(state.schedule));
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
  return `${mins}:${String(secs).padStart(2, "0")}`;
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

function findActiveRoutine(date) {
  const dow = date.getDay();
  for (const [name, r] of Object.entries(state.schedule.routines)) {
    if ((r.activeDays || []).includes(dow)) return name;
  }
  return null;
}

function computeToday(now) {
  const rk = findActiveRoutine(now);
  if (!rk) {
    return { routineName: null, events: [], bigTime: "", subtitle: "No school / events today.", timeRange: "", activeIdx: -1, progress: null };
  }
  const routine = state.schedule.routines[rk];
  const events = (routine.events || [])
    .filter((e) => !state.removedPeriods.includes(e.name))
    .map((e) => ({
      name: e.name,
      label: displayPeriodName(e.name),
      start: parseHhmmToSecs(e.startTime),
      end: parseHhmmToSecs(e.endTime),
    }))
    .sort((a, b) => a.start - b.start);

  const nowSecs = now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds();
  if (!events.length) {
    return { routineName: rk, events, bigTime: "", subtitle: "No events for today.", timeRange: "", activeIdx: -1, progress: null };
  }
  if (nowSecs < events[0].start) {
    return {
      routineName: rk,
      events,
      bigTime: formatCountdown(events[0].start - nowSecs),
      subtitle: `Until ${events[0].label}`,
      timeRange: `${formatSecs12h(events[0].start)} to ${formatSecs12h(events[0].end)}`,
      activeIdx: -1,
      progress: null,
    };
  }
  for (let i = 0; i < events.length; i++) {
    const ev = events[i];
    if (nowSecs >= ev.start && nowSecs < ev.end) {
      const pct = Math.min(100, Math.max(0, ((nowSecs - ev.start) / Math.max(1, ev.end - ev.start)) * 100));
      return {
        routineName: rk,
        events,
        bigTime: formatCountdown(ev.end - nowSecs),
        subtitle: `End of ${ev.label}`,
        timeRange: `${formatSecs12h(ev.start)} to ${formatSecs12h(ev.end)}`,
        activeIdx: i,
        progress: pct,
      };
    }
    if (i + 1 < events.length && nowSecs >= ev.end && nowSecs < events[i + 1].start) {
      const next = events[i + 1];
      return {
        routineName: rk,
        events,
        bigTime: formatCountdown(next.start - nowSecs),
        subtitle: `Until ${next.label}`,
        timeRange: `${formatSecs12h(next.start)} to ${formatSecs12h(next.end)}`,
        activeIdx: -1,
        progress: null,
      };
    }
  }
  return { routineName: rk, events, bigTime: "", subtitle: "All events have ended for today.", timeRange: "", activeIdx: -1, progress: null };
}

function exportIcs() {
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

function renderHome(root) {
  const now = new Date();
  const info = computeToday(now);
  const dateLabel = now.toLocaleDateString(undefined, { weekday: "long", month: "long", day: "numeric", year: "numeric" });

  root.innerHTML = `
    <section class="card hero-countdown">
      <div style="font-size:14px;font-weight:600;color:var(--w700);margin-bottom:8px;">
        ${escapeHtml(state.schedule.about.name)} • ${escapeHtml(dateLabel)}${info.routineName ? ` • ${escapeHtml(info.routineName)}` : ""}
      </div>
      ${info.bigTime ? `<h1 class="big-time" id="live-big-time">${escapeHtml(info.bigTime)}</h1>` : ""}
      <p class="subtitle" id="live-subtitle">${escapeHtml(info.subtitle)}</p>
      ${info.timeRange ? `<p class="time-range" id="live-range">${escapeHtml(info.timeRange)}</p>` : ""}
      ${info.progress !== null ? `<div class="progress-track"><div class="progress-fill" id="live-progress" style="width:${info.progress.toFixed(1)}%"></div></div>` : ""}
    </section>

    <section class="card">
      <h2 class="section-title">Today's Schedule:</h2>
      ${info.events.length
        ? info.events.map((ev, i) => `
          <div class="schedule-row ${i === info.activeIdx ? "active" : ""}">
            <span>${escapeHtml(ev.label)}</span>
            <span>${formatSecs12h(ev.start)} – ${formatSecs12h(ev.end)}</span>
          </div>`).join("")
        : `<p style="margin:0;color:var(--w700);">No scheduled events for today. Open <strong>Create</strong> to add or customize routines.</p>`}
    </section>

    <div class="badges">
      <a class="badge-link" href="https://apps.apple.com" target="_blank" rel="noopener" aria-label="Download on the App Store">
        <img src="/mobile/apple.svg" alt="Download on the App Store" />
      </a>
      <a class="badge-link" href="https://play.google.com" target="_blank" rel="noopener" aria-label="Get it on Google Play">
        <img src="/mobile/google-play-badge.png" alt="Get it on Google Play" />
      </a>
    </div>
  `;
}

function renderCreate(root) {
  const routineNames = Object.keys(state.schedule.routines);
  if (!state.schedule.routines[state.currentRoutine]) {
    state.currentRoutine = routineNames[0] || "";
  }
  const routine = state.schedule.routines[state.currentRoutine];

  root.innerHTML = `
    <section class="card">
      <div class="btn-row">
        <button class="btn btn-primary" id="btn-import-dvhs">Import DVHS Schedule</button>
        <button class="btn" id="btn-import-default">Import Default Schedule</button>
        <button class="btn" id="btn-export-ics">Export .ics</button>
        <button class="btn btn-danger" id="btn-reset">Reset to Default</button>
      </div>
      <div class="grid-2">
        <div class="field">
          <label for="sched-name">Schedule Name</label>
          <input id="sched-name" value="${escapeAttr(state.schedule.about.name)}" />
        </div>
        <div class="field">
          <label for="sched-start">Start Date</label>
          <input id="sched-start" type="date" value="${escapeAttr(state.schedule.about.startDate)}" />
        </div>
        <div class="field">
          <label for="sched-end">End Date</label>
          <input id="sched-end" type="date" value="${escapeAttr(state.schedule.about.endDate)}" />
        </div>
      </div>
    </section>

    <section class="card">
      <div class="btn-row">
        ${routineNames.map((rn) => `<button class="btn ${rn === state.currentRoutine ? "btn-primary" : ""}" data-select-routine="${escapeAttr(rn)}">${escapeHtml(rn)}</button>`).join("")}
        <button class="btn" id="btn-add-routine">+ Add Routine</button>
      </div>

      ${routine ? `
        <h2 class="section-title">${escapeHtml(state.currentRoutine)}'s Events</h2>
        <div id="event-rows">
          ${routine.events.map((ev, idx) => `
            <div class="event-editor-row" data-ev-idx="${idx}">
              <input data-field="name" value="${escapeAttr(ev.name)}" aria-label="Event Name" />
              <input data-field="startTime" type="time" value="${escapeAttr(ev.startTime)}" aria-label="Start Time" />
              <input data-field="endTime" type="time" value="${escapeAttr(ev.endTime)}" aria-label="End Time" />
              <button class="btn btn-danger" data-del-ev="${idx}">Delete</button>
            </div>`).join("")}
        </div>
        <div class="btn-row" style="margin-top:12px;">
          <button class="btn btn-primary" id="btn-add-event">Add Event</button>
        </div>

        <h3 style="margin:20px 0 6px;font-size:16px;">Active Days for ${escapeHtml(state.currentRoutine)}</h3>
        <div class="day-chips">
          ${WEEKDAYS.map((label, d) => `
            <button class="day-chip ${(routine.activeDays || []).includes(d) ? "active" : ""}" data-toggle-day="${d}">${label}</button>`).join("")}
        </div>
      ` : ""}
    </section>
  `;

  root.querySelector("#btn-import-dvhs").onclick = () => {
    state.schedule = dvhsFallbackSchedule();
    state.currentRoutine = Object.keys(state.schedule.routines)[0];
    state.periodNames = {};
    state.removedPeriods = [];
    saveState();
    showToast("Imported Dougherty Valley High School schedule.");
    render();
  };
  root.querySelector("#btn-import-default").onclick = () => {
    state.schedule = defaultSchedule();
    state.currentRoutine = Object.keys(state.schedule.routines)[0];
    state.periodNames = {};
    state.removedPeriods = [];
    saveState();
    showToast("Imported Default Schedule.");
    render();
  };
  root.querySelector("#btn-export-ics").onclick = exportIcs;
  root.querySelector("#btn-reset").onclick = () => {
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

  root.querySelectorAll("[data-select-routine]").forEach((btn) => {
    btn.onclick = () => { state.currentRoutine = btn.dataset.selectRoutine; render(); };
  });

  root.querySelector("#btn-add-routine").onclick = () => {
    const n = `Routine ${Object.keys(state.schedule.routines).length + 1}`;
    state.schedule.routines[n] = { activeDays: [], events: [{ name: "Event 1", startTime: "08:00", endTime: "09:00" }] };
    state.currentRoutine = n;
    saveState();
    render();
  };

  if (routine) {
    root.querySelectorAll(".event-editor-row").forEach((row) => {
      const idx = Number(row.dataset.evIdx);
      row.querySelectorAll("input").forEach((inp) => {
        inp.oninput = () => {
          routine.events[idx][inp.dataset.field] = inp.value;
          saveState();
        };
      });
    });
    root.querySelectorAll("[data-del-ev]").forEach((btn) => {
      btn.onclick = () => {
        routine.events.splice(Number(btn.dataset.delEv), 1);
        saveState();
        render();
      };
    });
    root.querySelector("#btn-add-event").onclick = () => {
      routine.events.push({ name: `Event ${routine.events.length + 1}`, startTime: "14:00", endTime: "14:50" });
      saveState();
      render();
    };
    root.querySelectorAll("[data-toggle-day]").forEach((btn) => {
      btn.onclick = () => {
        const d = Number(btn.dataset.toggleDay);
        const days = routine.activeDays || [];
        const i = days.indexOf(d);
        if (i >= 0) days.splice(i, 1);
        else days.push(d);
        routine.activeDays = days.sort((a, b) => a - b);
        saveState();
        render();
      };
    });
  }
}

function renderSettings(root) {
  const allPeriods = new Set();
  for (const r of Object.values(state.schedule.routines)) {
    for (const ev of r.events || []) allPeriods.add(ev.name);
  }
  const periods = [...allPeriods];

  root.innerHTML = `
    <section class="card">
      <h2 class="section-title">Period Names & Visibility</h2>
      <p style="margin-top:0;color:var(--w700);">Customize display names or hide periods you don't have (such as A Period or Lunch).</p>
      ${periods.map((p) => {
        const hidden = state.removedPeriods.includes(p);
        return `
          <div class="schedule-row">
            <div style="flex:1;margin-right:12px;">
              <label style="font-size:12px;color:var(--w700);display:block;">${escapeHtml(p)}</label>
              <input data-rename-period="${escapeAttr(p)}" value="${escapeAttr(state.periodNames[p] || "")}" placeholder="${escapeAttr(displayPeriodName(p))}" style="width:100%;padding:6px 10px;border-radius:6px;border:2px solid var(--w400);font-family:inherit;" />
            </div>
            <button class="btn ${hidden ? "btn-danger" : ""}" data-toggle-period="${escapeAttr(p)}">${hidden ? "Hidden" : "Visible"}</button>
          </div>`;
      }).join("")}
    </section>
  `;

  root.querySelectorAll("[data-rename-period]").forEach((inp) => {
    inp.oninput = () => {
      state.periodNames[inp.dataset.renamePeriod] = inp.value;
      saveState();
    };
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

function renderAbout(root) {
  root.innerHTML = `
    <section class="card">
      <h1 class="section-title" style="font-size:28px;">About Scheduli</h1>
      <p>Scheduli helps students and teachers track their exact bell schedule with a live countdown, custom period names, block-day support, and native iOS & Android home screen widgets.</p>
      <p>Built from the unified <strong>Rust + GPUI</strong> monorepo (<code>scheduli-web-gpui</code> + <code>scheduli-mobile-gpui</code>).</p>
    </section>
  `;
}

function renderCredits(root) {
  root.innerHTML = `
    <section class="card">
      <h1 class="section-title">Credits</h1>
      <p>Created by Dominic Seung. Rewritten into Rust + GPUI for desktop, web, iOS, and Android.</p>
      <p>Typography: Poppins (Google Fonts). Icons: FontAwesome 6 & Heroicons.</p>
    </section>
  `;
}

function renderFeedback(root) {
  root.innerHTML = `
    <section class="card">
      <h1 class="section-title">Feedback</h1>
      <p>Found a bell-schedule update or have a feature request? Open an issue or pull request on the Scheduli GitHub repository.</p>
    </section>
  `;
}

function renderPrivacy(root) {
  root.innerHTML = `
    <section class="card">
      <h1 class="section-title">Privacy Policy</h1>
      <p>Scheduli stores your schedules, custom period names, and settings locally in your browser (<code>localStorage</code>) and on-device. No personal schedule data is sent to external servers.</p>
    </section>
  `;
}

function escapeHtml(str) {
  return String(str ?? "").replace(/[&<>"']/g, (m) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[m]));
}

function escapeAttr(str) {
  return escapeHtml(str);
}

function render() {
  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.route === state.route);
  });
  const root = document.getElementById("page-root");
  switch (state.route) {
    case "home": renderHome(root); break;
    case "about": renderAbout(root); break;
    case "create": renderCreate(root); break;
    case "settings": renderSettings(root); break;
    case "credits": renderCredits(root); break;
    case "feedback": renderFeedback(root); break;
    case "privacy": renderPrivacy(root); break;
    default: renderHome(root); break;
  }
}

document.querySelectorAll("[data-route]").forEach((el) => {
  el.addEventListener("click", (e) => {
    e.preventDefault();
    state.route = el.dataset.route;
    window.history.pushState({}, "", state.route === "home" ? "/" : `/${state.route}`);
    render();
  });
});

const initialPath = window.location.pathname.replace(/^\/+|\/+$/g, "");
if (["home", "about", "create", "settings", "credits", "feedback", "privacy"].includes(initialPath)) {
  state.route = initialPath;
}

render();
setInterval(() => {
  if (state.route === "home") renderHome(document.getElementById("page-root"));
}, 1000);
