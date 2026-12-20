(() => {
  "use strict";
  const $ = id => document.getElementById(id);
  const root = document.documentElement;
  const data = JSON.parse($("data").textContent);
  const works = data.works;
  const byId = new Map();
  const variants = new Map();
  const tabs = [...document.querySelectorAll("[data-tab]")];
  const compact = matchMedia("(max-width: 820px)");
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const numbers = "〇一二三四五六七八九十".split("");
  const volumeName = n => `第${n <= 10 ? numbers[n] : n === 20 ? "二十" : "十" + numbers[n - 10]}卷`;
  const width = text => text.replace(/[！-～]/gu, c => String.fromCharCode(c.charCodeAt(0) - 65248));
  const key = text => [...width(text).toLowerCase()]
    .map(c => variants.get(c) || c).join("").replace(/[^\p{L}\p{N}]/gu, "")
    .replaceAll("纪念刘和珍", "记念刘和珍").replaceAll("为了忘却的纪念", "为了忘却的记念")
    .replaceAll("朝华夕拾", "朝花夕拾").replaceAll("古小说钩沈", "古小说钩沉");

  const pairs = [...data.variants];
  for (let i = 0; i < pairs.length; i += 2) variants.set(pairs[i], pairs[i + 1]);
  works.forEach((w, i) => {
    w.i = i;
    w.volume = Number(w.id.split(".")[0]);
    w.keys = [w.title, w.title.split("（")[0], w.book + w.title, w.name, w.book].map(key);
    w.source = w.views[0][1].split("\n").slice(1, -5).join("\n");
    byId.set(w.id, w);
  });

  function load(name, fallback) {
    try {
      return JSON.parse(localStorage.getItem("luxun.rs." + name)) ?? fallback;
    } catch { return fallback; }
  }
  function store(name, value) {
    try {
      localStorage.setItem("luxun.rs." + name, JSON.stringify(value));
      return true;
    } catch { return false; }
  }
  const pins = load("saved", []);
  const saved = new Set(Array.isArray(pins) ? pins.filter(id => byId.has(id)) : []);
  let current, variant, hits = [], selected, mode = "contents", timer;
  let query = "", needle = "", sourceOnly = false;
  const mobileOpen = () => document.body.classList.contains("drawer-open");
  const navigationScoped = () => query !== "" || mode !== "contents" || $("only").checked;
  const pinned = () => saved.has(current.id);
  const pressed = (el, value) => el.setAttribute("aria-pressed", String(value));

  function message(text) {
    $("toast").textContent = text;
    $("toast").hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { $("toast").hidden = true; }, 2600);
  }
  function drawer(open) {
    open = compact.matches && open;
    document.body.classList.toggle("drawer-open", open);
    $("menu").setAttribute("aria-expanded", String(open));
    $("veil").hidden = !open;
    $("desk").inert = open;
    document.querySelector(".mast").inert = open;
    if (open) {
      $("dismiss").focus();
      reveal();
    } else if (compact.matches) {
      $("menu").focus();
    }
  }
  function options(el, values, chosen) {
    el.replaceChildren(...values.map(([value, label]) => new Option(label, value)));
    el.value = String(chosen);
  }
  function books(volume, book = "") {
    const names = new Set(works.filter(w => !volume || w.volume === volume).map(w => w.book));
    options($("book"), [["", volume ? "本卷全部" : "全部书目"], ...[...names].map(n => [n, n])], book);
  }
  function browseHere() {
    mode = "contents";
    $("volume").value = String(current.volume);
    books(current.volume, current.book);
    $("query").value = "";
    $("only").checked = false;
  }
  function filtered() {
    const v = Number($("volume").value);
    const book = $("book").value;
    if (query) return works;
    if (mode === "saved") return [...saved].reverse().map(id => byId.get(id));
    if (mode === "routes") return data.routes[Number($("route").value)].ids.map(id => byId.get(id));
    return works.filter(w => (!v || w.volume === v) && (!book || w.book === book));
  }

  function search(w, folded, address) {
    if (!query) return { w, view: 0 };
    if (!needle) return null;
    if (sourceOnly) {
      const lines = w.source.split("\n");
      const line = lines.findIndex(s => s.includes(needle));
      if (line === -1) return null;
      return { w, view: 0, excerpt: `L${line + 1}  ${lines[line].trim()}`, rank: 0 };
    }
    if (address) return address === w.id ? { w, view: 0, rank: 0 } : null;
    const exact = folded ? w.keys.indexOf(folded) : -1;
    const header = exact >= 0 || w.title.includes(needle) || w.name.includes(needle)
      || w.book.includes(needle) || (folded && w.keys.some(k => k.includes(folded)));
    const first = w.views.findIndex(v => v[0].includes(needle));
    const view = Math.max(first, 0);
    const isNote = w.note.includes(needle);
    if (!header && first < 0 && !isNote) return null;
    const text = first >= 0 ? w.views[view][0] : isNote ? w.note : "";
    const line = text.split("\n").find(s => s.includes(needle)) || "";
    const excerpt = (view ? "换一笔 · " : "") + line;
    return { w, view, excerpt, rank: exact >= 0 ? exact : header ? 5 : 6 };
  }

  function highlight(node, text, find) {
    if (!find || !text.includes(find)) {
      node.append(text);
      return;
    }
    text.split(find).forEach((part, i) => {
      if (i) {
        const mark = document.createElement("mark");
        mark.textContent = find;
        node.append(mark);
      }
      if (part) node.append(part);
    });
  }
  function el(tag, cls, text) {
    const element = document.createElement(tag);
    element.className = cls;
    if (text) element.textContent = text;
    return element;
  }
  function reveal() {
    if (!selected || !selected.isConnected) return;
    const box = $("listing").getBoundingClientRect();
    const row = selected.getBoundingClientRect();
    if (row.top < box.top || row.bottom > box.bottom) {
      $("listing").scrollTop += row.top - box.top - (box.height - row.height) / 2;
    }
  }
  function activate(scroll) {
    if (selected) selected.removeAttribute("aria-current");
    selected = $("listing").querySelector(`[data-id="${current.id}"]`);
    if (selected) {
      selected.setAttribute("aria-current", "page");
      selected.href = hash(current, variant);
    }
    if (scroll) reveal();
  }
  function listing(scroll = false) {
    query = $("query").value.trim();
    sourceOnly = query.startsWith("rust:");
    needle = (sourceOnly ? query.slice(5) : query).trim();
    const folded = key(needle);
    const number = width(needle).match(/^(\d+)[.:\s]\s*(\d+)$/);
    const id = number ? `${Number(number[1])}.${String(Number(number[2])).padStart(2, "0")}` : "";
    hits = filtered().filter(w => !$("only").checked || w.labels)
      .map(w => search(w, folded, id)).filter(Boolean);
    if (query) hits.sort((a, b) => a.rank - b.rank);
    $("clear").hidden = !$("query").value;
    $("hint").hidden = !$("clear").hidden;
    $("scopes").hidden = !!query || mode !== "contents";
    $("route-picker").hidden = !!query || mode !== "routes";
    for (const tab of tabs) pressed(tab, !query && mode === tab.dataset.tab);
    $("route-note").textContent = data.routes[Number($("route").value)].note;
    $("amount").textContent = `${query ? (sourceOnly ? "源码" : "全书") + " · " : ""}${hits.length} 篇`;
    $("shuffle").disabled = !hits.length;
    const fragment = document.createDocumentFragment();
    let last = "";
    for (const {w, view, excerpt} of hits) {
      if (w.book !== last && !query && mode === "contents" && !$("book").value) {
        fragment.append(el("h3", "group-title", w.book));
      }
      last = w.book;
      const a = document.createElement("a");
      a.href = hash(w, view);
      a.dataset.id = w.id;
      a.title = `${w.id} 《${w.book}》 · ${w.title}`;
      const title = el("span", "hit");
      highlight(title, w.title, sourceOnly ? "" : needle);
      a.append(el("span", "id", w.id), title);
      if (w.labels) a.append(el("span", "lozenge", "◇"));
      if (excerpt || query || mode !== "contents") {
        const sample = el("span", "sample");
        highlight(sample, excerpt || `《${w.book}》 · ${w.name}`, needle);
        a.append(sample);
      }
      fragment.append(a);
    }
    if (!hits.length) {
      const tip = query ? "没有找到。可以试试「闰土」「1.27」或「rust:take()」。"
        : $("only").checked ? "这里没有可切换的篇目。取消「可换一笔」可查看全部。"
        : "还没有书签。打开一篇，点「存书签」即可收藏。";
      fragment.append(el("p", "empty", tip));
    }
    $("listing").replaceChildren(fragment);
    $("listing").scrollTop = 0;
    activate(scroll);
    footer();
  }

  function rust(program) {
    const token = /\/\/.*|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'|\b(?:as|break|const|continue|else|enum|false|fn|for|if|in|let|loop|match|mod|move|mut|pub|ref|return|self|static|struct|true|use|while)\b|\b(?:String|Vec|Some|None|Ok|Err|Option|Result|bool|usize|[iu]\d+|\d+)\b|(?:format|vec|println|matches)!/gu;
    const fragment = document.createDocumentFragment();
    let line = 0;
    const lines = program.trimEnd().split("\n");
    for (const text of lines) {
      const row = el("span", "row");
      const matched = sourceOnly && needle && line > 0 && line < lines.length - 4 && text.includes(needle);
      if (matched) {
        highlight(row, text, needle);
      } else {
        let end = 0;
        for (const m of text.matchAll(token)) {
          const word = m[0];
          row.append(text.slice(end, m.index));
          const cls = word.startsWith("//") ? "comment" : /^["']/.test(word) ? "literal"
            : /^([A-Z0-9]|true|false|bool|usize|[iu]\d)/.test(word) ? "value" : "keyword";
          row.append(el("span", cls, word));
          end = m.index + word.length;
        }
        row.append(text.slice(end));
      }
      fragment.append(row, "\n");
      line++;
    }
    $("code").replaceChildren(fragment);
  }
  function bookmark() {
    pressed($("mark"), pinned());
    $("mark").title = pinned() ? "移除书签" : "添加书签";
    $("mark").setAttribute("aria-label", $("mark").title);
    $("mark").querySelector("span").textContent = pinned() ? "已收藏" : "存书签";
  }
  function body() {
    const w = current;
    const [output, program] = w.views[variant];
    document.title = `${w.title} · ${w.book} | 鲁迅全集.rs`;
    $("ident").textContent = w.id;
    $("source").textContent = `${volumeName(w.volume)} · ${w.book}`;
    $("title").textContent = w.title;
    $("title").classList.toggle("long", [...w.title].length > 10);
    $("prose").replaceChildren();
    highlight($("prose"), output, sourceOnly ? "" : needle);
    $("options").hidden = !w.labels;
    if (w.labels) {
      [$("original"), $("alternate")].forEach((button, i) => {
        button.textContent = w.labels[i];
        pressed(button, variant === i);
      });
    }
    $("annotation").hidden = !w.note;
    $("note").replaceChildren();
    highlight($("note"), w.note, sourceOnly ? "" : needle);
    $("scan").href = data.volumes[w.volume - 1] + "#page=" + w.page;
    $("scan").querySelector("span").textContent = `原书 PDF · 文件第 ${w.page} 页`;
    $("command").textContent = `rustc --edition=2024 ${filename()} -o read`;
    rust(program);
    bookmark();
  }
  function around() {
    if (!navigationScoped()) {
      return [current.i, works.length, works[current.i - 1], works[current.i + 1]];
    }
    const i = hits.findIndex(hit => hit.w === current);
    return [i, hits.length, hits[i - 1]?.w, hits[i + 1]?.w];
  }
  function footer() {
    const [i, len, prev, next] = around();
    $("position").textContent = `${i + 1} / ${len}`;
    $("progress").style.width = `${len ? ((i + 1) / len * 100) : 0}%`;
    for (const [button, w, label] of [
      [$("previous"), prev, "上一篇"], [$("next"), next, i < 0 ? "从头读" : "下一篇"]
    ]) {
      button.disabled = !w;
      button.title = w ? `${label} · ${w.id} ${w.title}` : label;
      button.setAttribute("aria-label", button.title);
      button.querySelector("span").textContent = w ? w.title : label;
    }
  }
  function flip(delta) {
    const [, , prev, next] = around();
    const w = delta === 1 ? next : prev;
    if (w) go(w);
  }
  function hash(w, view) { return "#" + w.id + (view ? "-alt" : ""); }
  function writeHash(push) {
    const next = hash(current, variant);
    if (location.hash === next) return;
    try {
      if (push) history.pushState(null, "", next);
      else history.replaceState(null, "", next);
    } catch { location.hash = next; }
  }
  function openHash() {
    const id = location.hash.slice(1).replace(/-alt$/, "");
    const w = byId.get(id) || byId.get("1.27");
    current = w;
    variant = Number(!!w.labels && location.hash.endsWith("-alt"));
    browseHere();
    listing(true);
    body();
    $("sheet").scrollTop = 0;
    if (location.hash && !byId.has(id)) message("没有这个编号，已翻到《狂人日记》。");
  }
  function go(w) {
    current = w;
    variant = hits.find(h => h.w === w)?.view ?? 0;
    if (!navigationScoped() && !hits.some(h => h.w === w)) {
      browseHere();
      listing(true);
    } else {
      activate(true);
      footer();
    }
    if (sourceOnly) focusMode(false);
    if (mobileOpen()) drawer(false);
    body();
    writeHash(true);
    $("sheet").scrollTop = 0;
    $("title").focus({preventScroll: true});
    if (sourceOnly) {
      const line = $("code").querySelector("mark");
      if (line) line.scrollIntoView({block: "center"});
    }
  }
  function alt(view) {
    if (!current.labels || view === variant) return;
    variant = view;
    body();
    if (selected) selected.href = hash(current, variant);
    writeHash(false);
  }
  function focusMode(on) {
    $("desk").classList.toggle("text-only", on);
    $("focus").textContent = on ? "并读源码" : "只读文字";
    pressed($("focus"), on);
  }
  function applyTheme(night) {
    root.dataset.theme = night ? "night" : "day";
    pressed($("theme"), night);
    $("theme").querySelector("use").setAttribute("href", night ? "#i-sun" : "#i-moon");
  }
  function chooseTab(tab) {
    mode = tab;
    $("query").value = "";
    $("only").checked = false;
    listing(true);
    body();
  }
  function filename() { return `luxun_${current.id.replace(".", "_")}${variant ? "_alt" : ""}.rs`; }

  $("save").onclick = () => {
    const a = document.createElement("a");
    const url = URL.createObjectURL(new Blob([current.views[variant][1]], {type: "text/plain;charset=utf-8"}));
    a.href = url;
    a.download = filename();
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 5000);
  };
  $("copy").onclick = async () => {
    const program = current.views[variant][1];
    try {
      await navigator.clipboard.writeText(program);
      message("已复制完整程序，包含 main()");
    } catch {
      const range = document.createRange();
      range.selectNodeContents($("code"));
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      message("已选中源码，请用系统复制命令。");
    }
  };
  $("mark").onclick = () => {
    if (pinned()) saved.delete(current.id);
    else saved.add(current.id);
    const stored = store("saved", [...saved]);
    bookmark();
    if (mode === "saved" && !query) listing(true);
    if (!stored) message("浏览器未允许保存，书签仅在本次阅读中有效。");
  };
  $("help").onclick = () => $("about").showModal();
  $("close").onclick = () => $("about").close();
  $("menu").onclick = () => drawer(true);
  $("veil").onclick = $("dismiss").onclick = () => drawer(false);
  compact.addEventListener("change", () => drawer(false));
  $("theme").onclick = () => {
    applyTheme(root.dataset.theme !== "night");
    store("night", root.dataset.theme === "night");
  };
  $("size").onclick = () => {
    const size = (Number(root.dataset.size) + 1) % 3;
    root.dataset.size = String(size);
    store("size", size);
    message(["标准字号", "较大字号", "大字号"][size]);
  };
  $("focus").onclick = () => focusMode(!$("desk").classList.contains("text-only"));
  $("original").onclick = () => alt(0);
  $("alternate").onclick = () => alt(1);
  $("previous").onclick = () => flip(-1);
  $("next").onclick = () => flip(1);
  $("volume").onchange = () => {
    books(Number($("volume").value));
    listing();
  };
  $("route").onchange = $("book").onchange = () => listing();
  $("only").onchange = () => listing(true);
  $("query").oninput = () => { listing(); body(); };
  $("clear").onclick = () => {
    $("query").value = "";
    listing(true);
    body();
    $("query").focus();
  };
  $("locate").onclick = () => { browseHere(); listing(true); body(); };
  $("shuffle").onclick = () => {
    const pool = hits.length > 1 ? hits.filter(h => h.w !== current) : hits;
    if (pool.length) go(pool[Math.floor(Math.random() * pool.length)].w);
  };
  for (const tab of tabs) tab.onclick = () => chooseTab(tab.dataset.tab);
  $("listing").onclick = e => {
    const target = e.target.closest("a[data-id]");
    if (!target || e.button || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    go(byId.get(target.dataset.id));
  };
  $("brand").onclick = e => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    current = byId.get("1.27");
    browseHere();
    listing(true);
    go(current);
  };
  window.addEventListener("hashchange", openHash);
  document.addEventListener("keydown", e => {
    if (e.isComposing || $("about").open || e.metaKey || e.altKey || e.ctrlKey) return;
    if (e.key === "Escape") {
      if (mobileOpen()) drawer(false);
      else if (query) $("clear").click();
      else $("query").blur();
      return;
    }
    if (e.target === $("query")) {
      if (e.key === "Enter" && hits.length) { e.preventDefault(); go(hits[0].w); }
      return;
    }
    if (e.key === "/") {
      e.preventDefault();
      if (compact.matches) drawer(true);
      $("query").focus();
      $("query").select();
    } else if (!mobileOpen() && e.target.tagName !== "SELECT" && ["ArrowLeft", "ArrowRight"].includes(e.key)) {
      e.preventDefault();
      flip(e.key === "ArrowLeft" ? -1 : 1);
    }
  });

  options($("volume"), [[0, "全部卷"], ...data.volumes.map((_, i) => [i + 1, volumeName(i + 1)])], 1);
  options($("route"), data.routes.map((r, i) => [i, r.name]), 0);
  applyTheme(load("night", dark.matches));
  root.dataset.size = String(Number(load("size", 0)) % 3);
  openHash();
})();
