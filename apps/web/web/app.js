const STORAGE_KEY = "currentSchedule";
const PERIOD_NAMES_KEY = "periodNames";
const REMOVED_KEY = "removedPeriods";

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
        days: [1, 2, 3, 4, 5],
        events: [
          { name: "Event 1", startTime: "08:30", endTime: "09:20" },
          { name: "Event 2", startTime: "09:30", endTime: "10:20" },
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
          : loadJson(STORAGE_KEY) || dvhsSchedule(),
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

function renderCreate(root) {
  if (!state.schedule) {
    state.schedule = defaultSchedule();
    state.currentRoutine = "Routine 1";
    saveState();
  }
  const routineNames = Object.keys(state.schedule.routines);
  if (!state.schedule.routines[state.currentRoutine]) {
    state.currentRoutine = routineNames[0] || "";
  }
  const routine = state.schedule.routines[state.currentRoutine];

  root.innerHTML = `
    <div class="next-container">
      <section class="panel-card">
        <h2 class="panel-title">Create / Edit Schedule</h2>
        <div class="btn-row">
          <button class="btn btn-primary" id="btn-import-dvhs">Import DVHS Schedule</button>
          <button class="btn" id="btn-import-default">Import Default Schedule</button>
          <button class="btn" id="btn-export-ics">Export .ics</button>
          <button class="btn btn-danger" id="btn-reset">Reset to Default</button>
        </div>
        <div class="grid-3">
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

      <section class="panel-card">
        <div class="btn-row">
          ${routineNames.map((rn) => `<button class="btn ${rn === state.currentRoutine ? "btn-primary" : ""}" data-select-routine="${escapeAttr(rn)}">${escapeHtml(rn)}</button>`).join("")}
          <button class="btn" id="btn-add-routine">+ Add Routine</button>
        </div>

        ${routine ? `
          <h3 class="panel-title" style="font-size:20px;">${escapeHtml(state.currentRoutine)}'s Events</h3>
          ${routine.events.map((ev, idx) => `
            <div class="event-editor-row" data-ev-idx="${idx}">
              <input data-field="name" value="${escapeAttr(ev.name)}" aria-label="Event Name" />
              <input data-field="startTime" type="time" value="${escapeAttr(ev.startTime)}" aria-label="Start Time" />
              <input data-field="endTime" type="time" value="${escapeAttr(ev.endTime)}" aria-label="End Time" />
              <button class="btn btn-danger" data-del-ev="${idx}">Delete</button>
            </div>`).join("")}
          <div class="btn-row" style="margin-top:14px;">
            <button class="btn btn-primary" id="btn-add-event">Add Event</button>
          </div>

          <h4 style="margin:22px 0 6px;font-size:16px;">Active Days for ${escapeHtml(state.currentRoutine)}</h4>
          <div class="day-chips">
            ${WEEKDAYS.map((label, d) => {
              const days = routine.days || routine.activeDays || [];
              return `<button class="day-chip ${days.includes(d) ? "active" : ""}" data-toggle-day="${d}">${label}</button>`;
            }).join("")}
          </div>
        ` : ""}
      </section>
    </div>
  `;

  root.querySelector("#btn-import-dvhs").onclick = () => {
    state.schedule = dvhsSchedule();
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
    state.schedule.routines[n] = { days: [], events: [{ name: "Event 1", startTime: "08:00", endTime: "09:00" }] };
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
        const days = routine.days || routine.activeDays || [];
        const i = days.indexOf(d);
        if (i >= 0) days.splice(i, 1);
        else days.push(d);
        routine.days = days.sort((a, b) => a - b);
        saveState();
        render();
      };
    });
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
