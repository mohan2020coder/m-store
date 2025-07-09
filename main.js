import init, { DocStore } from "./pkg/m_store.js";

let store;

async function initWasm() {
  await init();
  store = new DocStore();
  log("✅ DocStore initialized.");
}
function mapToObject(value) {
  if (value instanceof Map) {
    const obj = {};
    for (const [k, v] of value.entries()) {
      obj[k] = mapToObject(v); // recursive
    }
    return obj;
  } else if (Array.isArray(value)) {
    return value.map(mapToObject);
  } else {
    return value;
  }
}
function log(message) {
  const output = document.getElementById("output");
  if (typeof message === "string") {
    output.textContent = message;
  } else {
    try {
      const fixed = mapToObject(message);
      output.textContent = JSON.stringify(fixed, null, 2);
    } catch (e) {
      output.textContent = String(message);
    }
  }
}

window.runEditor = () => {
  const input = document.getElementById("editor").value;

  try {
    const parsed = JSON.parse(input);
    const fn = parsed.fn;
    const data = parsed.data;

    let result;

    switch (fn) {
      case "insert_one":
        result = store.insert_one(data);
        break;
      case "get_one":
        result = store.get_one(data);
        break;
      case "insert_many":
          console.log("Before insert_many:", data);
          result = store.insert_many(data);
          console.log("Result of insert_many:", result);
          break;
        
      case "get_all":
          result = store.get_all();
          // console.log("Result of get_all:", result);
          console.log(mapToObject(result));

          console.log(JSON.stringify(result, null, 2));

          break;
      case "search":
        result = store.search(data);
        break;
      case "update":
        store.update(data.id, data.update);
        result = "✅ Updated successfully.";
        break;
      case "delete_one":
        store.delete_one(data);
        result = "🗑️ Deleted successfully.";
        break;
      case "export":
        result = store.export();
        break;
      case "import":
        store = DocStore.import(data);
        result = "📥 Imported successfully.";
        break;
      default:
        result = "❌ Unknown function: " + fn;
    }

    log(result);
  } catch (err) {
    log("🚨 Error: " + (err.message || String(err)));
  }
};


window.fillExample = (fn) => {
  const examples = {
    insert_one: {
      fn: "insert_one",
      data: { name: "Alice", age: 30 }
    },
    insert_many: {
      fn: "insert_many",
      data: [{ name: "Bob" }, { name: "Carol" }]
    },
    get_one: {
      fn: "get_one",
      data: 0
    },
    get_all: {
      fn: "get_all"
    },
    search: {
      fn: "search",
      data: { name: "Alice" }
    },
    update: {
      fn: "update",
      data: { id: 0, update: { age: 31 } }
    },
    delete_one: {
      fn: "delete_one",
      data: 0
    },
    export: {
      fn: "export"
    },
    import: {
      fn: "import",
      data: {
        next_id: 3,
        data: [
          [0, { name: "Alice", age: 30 }],
          [1, { name: "Bob" }],
          [2, { name: "Carol" }]
        ]
      }
    }
  };

  document.getElementById("editor").value = JSON.stringify(examples[fn], null, 2);
};

initWasm();
