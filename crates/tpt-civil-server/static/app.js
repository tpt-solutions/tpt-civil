// Plain script, no framework. Talks to /api/apps, /api/inputs, /api/examples and /api/report.
// On the static page (WebAssembly build) wasm-bridge.js answers those calls instead of a server.
//
// The input form is built from the app's input template (GET /api/inputs). Each scalar in the
// template becomes a field; a table becomes a group of fields; a list is edited as JSON.
(function () {
  const $ = (id) => document.getElementById(id);
  let examples = [];

  function extension(format) {
    return { json: "json", text: "txt", csv: "csv" }[format] || "txt";
  }

  function isTable(v) {
    return v !== null && typeof v === "object" && !Array.isArray(v);
  }

  // `over` wins: tables are merged key by key; any other value (a number, a list) replaces.
  function merge(base, over) {
    if (!isTable(base) || !isTable(over)) return over === undefined ? base : over;
    const out = {};
    for (const k of Object.keys(base)) out[k] = k in over ? merge(base[k], over[k]) : base[k];
    for (const k of Object.keys(over)) if (!(k in base)) out[k] = over[k];
    return out;
  }

  // Add the field(s) for one key of the template, under `path` (a list of keys).
  function addNode(parent, key, value, path) {
    const here = path.concat([key]);
    if (isTable(value)) {
      const box = document.createElement("fieldset");
      const legend = document.createElement("legend");
      legend.textContent = key;
      box.appendChild(legend);
      for (const k of Object.keys(value)) addNode(box, k, value[k], here);
      parent.appendChild(box);
      return;
    }
    const label = document.createElement("label");
    label.textContent = here.join(".");
    parent.appendChild(label);
    const input = document.createElement("input");
    input.dataset.path = JSON.stringify(here);
    if (typeof value === "number") {
      input.type = "number";
      input.step = "any";
      input.value = String(value);
      input.dataset.kind = "number";
    } else if (typeof value === "boolean") {
      input.type = "checkbox";
      input.checked = value;
      input.dataset.kind = "boolean";
    } else if (typeof value === "string") {
      input.type = "text";
      input.value = value;
      input.dataset.kind = "string";
    } else {
      // Lists (arrays of tables or numbers) are edited as JSON.
      const area = document.createElement("textarea");
      area.dataset.path = input.dataset.path;
      area.dataset.kind = "json";
      area.value = JSON.stringify(value, null, 2);
      parent.appendChild(area);
      return;
    }
    parent.appendChild(input);
  }

  // Build the form for `app`. With `values`, they are laid over the template (an example's inputs).
  async function loadForm(app, values) {
    const res = await fetch("/api/inputs?app=" + encodeURIComponent(app));
    if (!res.ok) throw new Error("no input form for " + app);
    const template = await res.json();
    const shown = values ? merge(template, values) : template;
    const form = $("form");
    form.innerHTML = "";
    for (const k of Object.keys(shown)) addNode(form, k, shown[k], []);
  }

  async function loadExamples(app) {
    const select = $("example");
    select.innerHTML = "";
    examples = [];
    const starter = document.createElement("option");
    starter.value = "";
    starter.textContent = "Starter values (the template)";
    select.appendChild(starter);
    const res = await fetch("/api/examples?app=" + encodeURIComponent(app));
    if (!res.ok) return;
    examples = await res.json();
    examples.forEach(function (ex, i) {
      const opt = document.createElement("option");
      opt.value = String(i);
      opt.textContent = "Example: " + ex.title;
      select.appendChild(opt);
    });
  }

  // Build the request's inputs object from the form. Empty number fields are left out, so the
  // reference value applies.
  function collectInputs() {
    const out = {};
    const fields = $("form").querySelectorAll("[data-path]");
    for (const el of fields) {
      const path = JSON.parse(el.dataset.path);
      let value;
      switch (el.dataset.kind) {
        case "number":
          if (el.value.trim() === "") continue;
          value = Number(el.value);
          if (!Number.isFinite(value)) throw new Error(path.join(".") + " must be a number");
          break;
        case "boolean":
          value = el.checked;
          break;
        case "json":
          try {
            value = JSON.parse(el.value);
          } catch (e) {
            throw new Error(path.join(".") + " is not valid JSON: " + e.message);
          }
          break;
        default:
          value = el.value;
      }
      let node = out;
      for (const key of path.slice(0, -1)) {
        node[key] = node[key] || {};
        node = node[key];
      }
      node[path[path.length - 1]] = value;
    }
    return out;
  }

  async function loadApps() {
    const res = await fetch("/api/apps");
    const list = await res.json();
    for (const app of list.apps) {
      const opt = document.createElement("option");
      opt.value = app.id;
      opt.textContent = app.title;
      $("app").appendChild(opt);
    }
    await loadExamples($("app").value);
    await loadForm($("app").value);
  }

  function escapeRegExp(s) {
    return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  }

  // Outline the fields the message names: a full dotted path, or the field's own name as a word.
  function markFields(message) {
    for (const el of $("form").querySelectorAll("[data-path]")) {
      const path = JSON.parse(el.dataset.path);
      const leaf = path[path.length - 1];
      const named =
        message.includes(path.join(".")) ||
        new RegExp("(^|[^A-Za-z0-9_])" + escapeRegExp(leaf) + "($|[^A-Za-z0-9_])").test(message);
      el.classList.toggle("field-error", named);
    }
  }

  function clearMarks() {
    for (const el of $("form").querySelectorAll(".field-error")) el.classList.remove("field-error");
  }

  function showError(message) {
    $("status").innerHTML = "";
    const p = document.createElement("p");
    p.className = "error";
    p.textContent = message;
    $("status").appendChild(p);
    $("output").textContent = "";
    showNotChecked("");
    markFields(message);
    $("download").disabled = true;
    lastBody = null;
  }

  // The "Not checked" block of a text report: the heading line and the indented items after it.
  function notCheckedBlock(text) {
    const lines = text.split("\n");
    const at = lines.findIndex((l) => /^not checked/i.test(l.trim()));
    if (at < 0) return "";
    const out = [];
    for (let i = at; i < lines.length; i++) {
      if (i > at && lines[i].trim() === "") break;
      out.push(lines[i]);
    }
    return out.join("\n");
  }

  function showNotChecked(text) {
    const block = notCheckedBlock(text);
    $("not-checked-text").textContent = block;
    $("not-checked").classList.toggle("hidden", block === "");
  }

  // One request to the report route. Returns the response text and type, or throws its error.
  async function fetchReport(format) {
    const app = $("app").value;
    const body = { app: app, format: format, inputs: collectInputs() };
    const profile = $("profile").value.trim();
    if (profile) body.standards = profile;
    const res = await fetch("/api/report", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
    });
    const text = await res.text();
    if (!res.ok) {
      let message = text;
      try { message = JSON.parse(text).error; } catch (e) { /* keep raw text */ }
      throw new Error(message);
    }
    return { text: text, type: res.headers.get("content-type") || "text/plain", app: app };
  }

  let lastBody = null;
  let lastType = "text/plain";
  let lastName = "output.txt";

  function download(text, type, name) {
    const blob = new Blob([text], { type: type });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  }

  async function run() {
    const format = $("format").value;
    clearMarks();
    let report;
    $("run").disabled = true;
    $("status").textContent = "Running...";
    try {
      report = await fetchReport(format);
    } catch (e) {
      showError(e.message);
      return;
    } finally {
      $("run").disabled = false;
    }
    $("status").textContent = "Ran the model with the values in the form.";
    $("output").textContent = report.text;
    showNotChecked(format === "text" ? report.text : "");
    lastBody = report.text;
    lastType = report.type;
    lastName = report.app + "." + extension(format);
    $("download").disabled = false;
  }

  // Download a format directly, whatever the output selector shows.
  async function downloadAs(format) {
    clearMarks();
    try {
      const report = await fetchReport(format);
      download(report.text, report.type, report.app + "." + extension(format));
      $("status").textContent = "Downloaded " + report.app + "." + extension(format) + ".";
    } catch (e) {
      showError(e.message);
    }
  }

  $("app").addEventListener("change", function () {
    loadExamples($("app").value)
      .then(() => loadForm($("app").value))
      .catch(function (e) { showError(e.message); });
  });
  $("example").addEventListener("change", function () {
    const chosen = $("example").value;
    const values = chosen === "" ? null : examples[Number(chosen)].inputs;
    loadForm($("app").value, values).catch(function (e) { showError(e.message); });
  });
  $("run").addEventListener("click", run);
  $("download-json").addEventListener("click", () => downloadAs("json"));
  $("download-csv").addEventListener("click", () => downloadAs("csv"));
  $("download").addEventListener("click", function () {
    if (lastBody === null) return;
    download(lastBody, lastType, lastName);
  });
  $("profile-file").addEventListener("change", function (event) {
    const file = event.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = function () { $("profile").value = reader.result; };
    reader.readAsText(file);
  });

  // wasm-bridge.js sets tptReady when it has loaded the WebAssembly build (if there is one).
  (window.tptReady || Promise.resolve())
    .then(() => loadApps())
    .catch(function (e) { showError("Could not load the model list: " + e.message); });
})();
