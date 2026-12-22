// Plain script, no framework. Talks to /api/apps and /api/report.
(function () {
  const $ = (id) => document.getElementById(id);
  let lastBody = null;
  let lastType = "text/plain";
  let lastName = "output.txt";

  function extension(format) {
    return { json: "json", text: "txt", csv: "csv" }[format] || "txt";
  }

  function wallInputsVisible() {
    $("wall-inputs").classList.toggle("hidden", $("app").value !== "retaining-wall");
  }

  function wallInputs() {
    return {
      wall_type: $("wall_type").value,
      height_m: Number($("height_m").value),
      length_m: Number($("length_m").value),
      surcharge_kpa: Number($("surcharge_kpa").value),
    };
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
    wallInputsVisible();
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
    if (app === "retaining-wall") body.inputs = wallInputs();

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
      const inputs = res.headers.get("x-inputs");
      $("status").textContent = inputs === "json"
        ? "Ran with the inputs you entered."
        : "Ran the reference model for this asset.";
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

  $("app").addEventListener("change", wallInputsVisible);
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
