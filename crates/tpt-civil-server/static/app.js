// Plain script, no framework. Talks to /api/apps, /api/inputs and /api/report.
//
// The input form is built from the app's input template (GET /api/inputs). Each scalar in the
// template becomes a field; a table becomes a group of fields; a list is edited as JSON.
(function () {
  const $ = (id) => document.getElementById(id);
  let lastBody = null;
  let lastType = "text/plain";
  let lastName = "output.txt";

  function extension(format) {
    return { json: "json", text: "txt", csv: "csv" }[format] || "txt";
  }

  function isTable(v) {
    return v !== null && typeof v === "object" && !Array.isArray(v);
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

  async function loadForm(app) {
    const res = await fetch("/api/inputs?app=" + encodeURIComponent(app));
    if (!res.ok) throw new Error("no input form for " + app);
    const template = await res.json();
    const form = $("form");
    form.innerHTML = "";
    for (const k of Object.keys(template)) addNode(form, k, template[k], []);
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
    await loadForm($("app").value);
  }

  function showError(message) {
    $("status").innerHTML = "";
    const p = document.createElement("p");
    p.className = "error";
    p.textContent = message;
    $("status").appendChild(p);
    $("output").textContent = "";
    lastBody = null;
    $("download").disabled = true;
  }

  async function run() {
    const app = $("app").value;
    const format = $("format").value;
    const body = { app: app, format: format };
    const profile = $("profile").value.trim();
    if (profile) body.standards = profile;
    try {
      body.inputs = collectInputs();
    } catch (e) {
      showError(e.message);
      return;
    }

    $("run").disabled = true;
    $("status").textContent = "Running...";
    try {
      const res = await fetch("/api/report", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
      const text = await res.text();
      if (!res.ok) {
        let message = text;
        try { message = JSON.parse(text).error; } catch (e) { /* keep raw text */ }
        showError(message);
        return;
      }
      $("status").textContent = "Ran the model with the values in the form.";
      $("output").textContent = text;
      lastBody = text;
      lastType = res.headers.get("content-type") || "text/plain";
      lastName = app + "." + extension(format);
      $("download").disabled = false;
    } catch (e) {
      showError("Could not reach the server: " + e.message);
    } finally {
      $("run").disabled = false;
    }
  }

  $("app").addEventListener("change", function () {
    loadForm($("app").value).catch(function (e) { showError(e.message); });
  });
  $("run").addEventListener("click", run);
  $("download").addEventListener("click", function () {
    if (lastBody === null) return;
    const blob = new Blob([lastBody], { type: lastType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = lastName;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  });
  $("profile-file").addEventListener("change", function (event) {
    const file = event.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = function () { $("profile").value = reader.result; };
    reader.readAsText(file);
  });

  loadApps().catch(function (e) { showError("Could not load the model list: " + e.message); });
})();
