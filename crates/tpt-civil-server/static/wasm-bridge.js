// Runs the page without a server. Loads tpt_civil.wasm (the same route table as civil-server) and
// answers the page's /api/ requests with it. If the module is not there, the page keeps calling
// the server. `window.tptReady` resolves once the choice is made.
(function () {
  const realFetch = window.fetch.bind(window);
  window.tptReady = (async function () {
    if (!("WebAssembly" in window)) return;
    let wasm;
    try {
      const res = await realFetch("tpt_civil.wasm");
      if (!res.ok) return;
      const { instance } = await WebAssembly.instantiate(await res.arrayBuffer(), {});
      wasm = instance.exports;
    } catch (e) {
      return;
    }
    const encoder = new TextEncoder();
    const decoder = new TextDecoder();

    function call(request) {
      const bytes = encoder.encode(JSON.stringify(request));
      const ptr = wasm.alloc(bytes.length);
      new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
      const packed = wasm.handle(ptr, bytes.length); // a BigInt: (pointer << 32) | length
      wasm.dealloc(ptr, bytes.length);
      const outPtr = Number(packed >> 32n);
      const outLen = Number(packed & 0xffffffffn);
      const text = decoder.decode(new Uint8Array(wasm.memory.buffer, outPtr, outLen).slice());
      wasm.dealloc(outPtr, outLen);
      return JSON.parse(text);
    }

    window.fetch = async function (input, init) {
      const url = new URL(typeof input === "string" ? input : input.url, location.href);
      if (!url.pathname.startsWith("/api/")) return realFetch(input, init);
      const method = (init && init.method) || "GET";
      const body = init && typeof init.body === "string" ? init.body : "";
      const today = new Date().toISOString().slice(0, 10);
      const r = call({ method: method, target: url.pathname + url.search, body: body, today: today });
      return new Response(r.body, {
        status: r.status,
        headers: Object.assign({ "content-type": r.content_type }, r.headers),
      });
    };
  })();
})();
