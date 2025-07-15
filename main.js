import init, {
  greet,
  serialize_struct,
  deserialize_struct,
} from "./pkg/hello_wasm.js";
let lastBytes = null;
async function run() {
  await init();
  greet();
  document.getElementById("serialize-btn").onclick = () => {
    const x = parseInt(document.getElementById("input-x").value, 10);
    const y = parseInt(document.getElementById("input-y").value, 10);
    const setStr = document.getElementById("input-set").value;
    // Parse input like "1:one,2:two,3:three" into [{key: 1, value: "one"}, ...]
    const set = setStr
      .split(",")
      .map((pair) => {
        const [k, v] = pair.split(":").map((s) => s.trim());
        if (k === undefined || v === undefined || k === "") return null;
        const key = parseInt(k, 10);
        if (isNaN(key)) return null;
        return { key, value: v };
      })
      .filter((x) => x !== null);
    console.log("Parsed set array:", set);
    try {
      const result = serialize_struct(x, y, set);
      // Handle both promise and direct return (wasm-bindgen may return a promise)
      Promise.resolve(result)
        .then((bytes) => {
          lastBytes = bytes;
          const b64 = btoa(String.fromCharCode(...bytes));
          document.getElementById("bytes-output").textContent = b64;
        })
        .catch((e) => {
          document.getElementById("bytes-output").textContent = "Error: " + e;
        });
    } catch (e) {
      document.getElementById("bytes-output").textContent = "Error: " + e;
    }
  };
  document.getElementById("deserialize-btn").onclick = () => {
    if (!lastBytes) {
      document.getElementById("object-output").textContent =
        "No bytes to deserialize.";
      return;
    }
    try {
      const obj = deserialize_struct(lastBytes);
      Promise.resolve(obj)
        .then((result) => {
          // If set is already an array, just print it as-is
          let displayObj = result;
          if (Array.isArray(result.set)) {
            displayObj = { ...result, set: result.set };
          }
          document.getElementById("object-output").textContent = JSON.stringify(
            displayObj,
            null,
            2
          );
        })
        .catch((e) => {
          document.getElementById("object-output").textContent = "Error: " + e;
        });
    } catch (e) {
      document.getElementById("object-output").textContent = "Error: " + e;
    }
  };
}
run();
