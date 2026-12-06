(function () {
  "use strict";

  // ---- IPC (serialized queue: prevents response cross-wiring) ----
  window.__ipcResponse = function (data) {
    if (window.__pendingResolve) {
      var cb = window.__pendingResolve;
      window.__pendingResolve = null;
      cb(data);
    }
  };

  var _ipcQueue = [];
  var _ipcBusy = false;

  function _ipcPump() {
    if (_ipcBusy || _ipcQueue.length === 0) return;
    _ipcBusy = true;
    var job = _ipcQueue.shift();
    window.__pendingResolve = function (data) {
      _ipcBusy = false;
      job.resolve(data);
      _ipcPump();
    };
    window.ipc.postMessage(JSON.stringify(Object.assign({ action: job.action }, job.extra)));
  }

  function send(action, extra) {
    return new Promise(function (resolve) {
      _ipcQueue.push({ action: action, extra: extra || {}, resolve: resolve });
      _ipcPump();
    });
  }

  // ---- 类别定义 ----
  var CATEGORIES = [
    { id: "temp", name: "临时文件", icon: '<path d="M6 2h9l5 5v15H6z"/><path d="M14 2v6h6"/>' },
    { id: "winupdate", name: "Windows 更新缓存", icon: '<path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 3v5h-5"/>' },
    { id: "browser", name: "浏览器缓存", icon: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18"/>' },
    { id: "recycle", name: "回收站", icon: '<path d="M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14"/>' },
    { id: "thumb", name: "缩略图/图标缓存", icon: '<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="2"/><path d="M21 15l-5-5-9 9"/>' },
    { id: "crashlog", name: "崩溃转储/日志", icon: '<path d="M3 12h4l2-6 4 12 2-6h6"/>' },
    { id: "pkgcache", name: "包管理器缓存", icon: '<path d="M21 8l-9-5-9 5 9 5 9-5z"/><path d="M3 8v8l9 5 9-5V8"/>' },
    { id: "oldlog", name: "旧日志文件", icon: '<path d="M4 20V6a2 2 0 0 1 2-2h9l5 5v11z"/><path d="M14 4v6h6"/>' },
    { id: "tmpinstall", name: "临时安装包", icon: '<path d="M21 8l-9-5-9 5 9 5 9-5z"/><path d="M3 8v8l9 5 9-5V8"/>' }
  ];
  var SAFE_IDS = ["temp", "winupdate", "browser", "thumb", "crashlog", "pkgcache", "oldlog", "tmpinstall"];

  var checked = {};
  CATEGORIES.forEach(function (c) { checked[c.id] = c.id === "temp"; });
  var catSizes = {};
  var scanItems = [];

  // ---- DOM ----
  var categoriesEl = document.getElementById("categories");
  var scanBtn = document.getElementById("scanBtn");
  var cleanBtn = document.getElementById("cleanBtn");
  var smartBtn = document.getElementById("smartBtn");
  var historyBtn = document.getElementById("historyBtn");
  var summaryEl = document.getElementById("summary");
  var itemsEl = document.getElementById("items");
  var emptyEl = document.getElementById("emptyState");
  var confirmModal = document.getElementById("confirmModal");
  var confirmTitle = document.getElementById("confirmTitle");
  var confirmText = document.getElementById("confirmText");
  var confirmWarn = document.getElementById("confirmWarn");
  var confirmOk = document.getElementById("confirmOk");
  var confirmCancel = document.getElementById("confirmCancel");
  var historyCard = document.getElementById("historyCard");
  var historyBody = document.getElementById("historyBody");
  var historyModal = document.getElementById("historyModal");
  var historyModalBody = document.getElementById("historyModalBody");
  var historyClose = document.getElementById("historyClose");
  var diskCardsEl = document.getElementById("diskCards");
  var wlInput = document.getElementById("wlInput");
  var wlAddBtn = document.getElementById("wlAddBtn");
  var wlList = document.getElementById("wlList");
  var lastCleanEl = document.getElementById("lastClean");
  var schedEnabled = document.getElementById("schedEnabled");
  var schedFreq = document.getElementById("schedFreq");
  var schedTime = document.getElementById("schedTime");
  var schedSave = document.getElementById("schedSave");
  var schedState = document.getElementById("schedState");
  var schedStatus = document.getElementById("schedStatus");
  var cleanStatusEl = document.getElementById("cleanStatus");

  function fmtBytes(b) {
    if (!b) return "0 B";
    var units = ["B", "KB", "MB", "GB", "TB"];
    var i = Math.floor(Math.log(b) / Math.log(1024));
    if (i >= units.length) i = units.length - 1;
    return (b / Math.pow(1024, i)).toFixed(i === 0 ? 0 : 2) + " " + units[i];
  }

  function svg(inner) {
    return '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">' + inner + "</svg>";
  }

  // ---- 渲染类别 ----
  function renderCategories() {
    categoriesEl.innerHTML = "";
    CATEGORIES.forEach(function (c) {
      var el = document.createElement("div");
      el.className = "cat-item" + (checked[c.id] ? " checked" : "");
      el.dataset.cat = c.id;
      var size = catSizes[c.id] || 0;
      var max = 1;
      Object.keys(catSizes).forEach(function (k) { if (catSizes[k] > max) max = catSizes[k]; });
      var pct = size ? Math.max(2, Math.round(size / max * 100)) : 0;
      el.innerHTML =
        '<div class="cat-check"></div>' +
        '<div class="cat-icon">' + svg(c.icon) + "</div>" +
        '<div class="cat-name">' + c.name + "</div>" +
        '<div class="cat-size">' + (size ? fmtBytes(size) : "") + "</div>" +
        '<div class="cat-bar"><div class="cat-bar-fill" style="width:' + pct + '%"></div></div>';
      el.addEventListener("click", function () {
        checked[c.id] = !checked[c.id];
        el.classList.toggle("checked", checked[c.id]);
        updateCleanBtn();
      });
      categoriesEl.appendChild(el);
    });
  }

  function selectedCats() {
    return CATEGORIES.filter(function (c) { return checked[c.id]; }).map(function (c) { return c.id; });
  }

  function updateCleanBtn() {
    cleanBtn.disabled = selectedCats().length === 0;
  }

  // ---- 扫描 ----
  function scan() {
    summaryEl.classList.add("hidden");
    itemsEl.classList.add("hidden");
    emptyEl.classList.remove("hidden");
    emptyEl.querySelector("p").textContent = "扫描中...";
    send("scan", { categories: selectedCats() }).then(function (res) {
      if (!res || !res.ok) {
        emptyEl.querySelector("p").textContent = "扫描失败：" + (res && res.error || "未知错误");
        return;
      }
      scanItems = res.items || [];
      catSizes = res.catSizes || {};
      renderCategories();
      renderScanResult(res);
      loadDiskInfo();
    });
  }

  function renderScanResult(res) {
    emptyEl.classList.add("hidden");
    if (!res.items || res.items.length === 0) {
      emptyEl.classList.remove("hidden");
      emptyEl.querySelector("p").textContent = "没有可清理的项目";
      return;
    }
    summaryEl.classList.remove("hidden");
    summaryEl.innerHTML =
      "<div><div class='big'>" + fmtBytes(res.totalBytes) + "</div><div class='sub'>可清理 · " + res.items.length + " 项</div></div>" +
      "<div style='font-size:12px;color:var(--text2)'>扫描完成</div>";
    itemsEl.classList.remove("hidden");
    itemsEl.innerHTML = "";
    res.items.forEach(function (item) {
      var li = document.createElement("li");
      var warn = item.category === "recycle";
      li.innerHTML =
        "<span class='tag" + (warn ? " warn" : "") + "'>" + item.category + "</span>" +
        "<span class='p'>" + escapeHtml(item.path) + "</span>" +
        "<span class='s'>" + fmtBytes(item.size) + "</span>";
      itemsEl.appendChild(li);
    });
  }

  function escapeHtml(s) {
    return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }

  // ---- 清理 ----
  function requestClean() {
    var cats = selectedCats();
    if (cats.length === 0) return;
    var hasRecycle = cats.indexOf("recycle") !== -1;
    confirmTitle.textContent = "确认清理";
    confirmText.textContent = "确定清理选中的 " + cats.length + " 类垃圾吗？";
    confirmWarn.classList.toggle("hidden", !hasRecycle);
    if (hasRecycle) confirmWarn.textContent = "⚠ 回收站清空不可逆，请确认已检查内容。";
    confirmModal.classList.remove("hidden");
  }

  function doClean() {
    confirmModal.classList.add("hidden");
    var cats = selectedCats();
    cleanBtn.disabled = true;
    cleanBtn.textContent = "清理中...";
    send("clean", { categories: cats }).then(function (res) {
      cleanBtn.disabled = false;
      cleanBtn.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14"/></svg> 清理选中';
      if (!res || !res.ok) {
        showCleanStatus("清理失败：" + (res && res.error || "未知错误"), "err");
        return;
      }
      var msg = "清理完成，释放 " + fmtBytes(res.freedBytes);
      if (res.errors && res.errors.length) msg += "（" + res.errors.length + " 项失败，多为文件被占用）";
      showCleanStatus(msg, res.errors && res.errors.length ? "warn" : "ok");
      renderHistory(res.history || []);
      scan();
    });
  }

  // ---- 一键智能清理 ----
  function smartClean() {
    // 勾选安全类别（保留用户已勾选的 recycle）
    SAFE_IDS.forEach(function (id) { checked[id] = true; });
    renderCategories();
    updateCleanBtn();
    scan().then ? null : null;
    // 直接弹确认
    var cats = selectedCats();
    confirmTitle.textContent = "一键智能清理";
    confirmText.textContent = "将清理 " + cats.length + " 类安全垃圾（不含回收站）。确定执行？";
    confirmWarn.classList.add("hidden");
    confirmModal.classList.remove("hidden");
  }

  // ---- 历史 ----
  function renderHistory(entries) {
    if (!entries || entries.length === 0) {
      historyCard.classList.add("hidden");
      return;
    }
    historyCard.classList.remove("hidden");
    var rows = entries.slice(0, 5).map(function (e) {
      var cls = e.status === "ok" ? "ok" : "warn";
      var st = e.status === "ok" ? "✓ 成功" : "⚠ 部分失败";
      return "<tr><td>" + escapeHtml(e.time) + "</td><td>" + escapeHtml(e.categories.join("、")) + "</td><td>" + fmtBytes(e.freed_bytes) + "</td><td class='" + cls + "'>" + st + "</td></tr>";
    }).join("");
    historyBody.innerHTML = rows;
  }

  function openHistoryModal() {
    send("gethistory").then(function (res) {
      if (!res || !res.ok) return;
      var entries = res.entries || [];
      historyModalBody.innerHTML = entries.length ? entries.map(function (e) {
        var cls = e.status === "ok" ? "ok" : "warn";
        var st = e.status === "ok" ? "✓ 成功" : "⚠ 部分失败";
        return "<tr><td>" + escapeHtml(e.time) + "</td><td>" + escapeHtml(e.categories.join("、")) + "</td><td>" + fmtBytes(e.freed_bytes) + "</td><td class='" + cls + "'>" + st + "</td></tr>";
      }).join("") : "<tr><td colspan='4' style='text-align:center;color:var(--text3)'>暂无记录</td></tr>";
      historyModal.classList.remove("hidden");
    });
  }

  // ---- 白名单 ----
  function renderWhitelist(list) {
    wlList.innerHTML = "";
    (list || []).forEach(function (p) {
      var el = document.createElement("div");
      el.className = "wl-item";
      el.innerHTML = "<span class='wl-path'>" + escapeHtml(p) + "</span><span class='wl-del' title='删除'>✕</span>";
      el.querySelector(".wl-del").addEventListener("click", function () {
        send("removewhitelist", { path: p }).then(function (res) {
          if (res && res.ok) renderWhitelist(res.whitelist);
        });
      });
      wlList.appendChild(el);
    });
  }

  // ---- 磁盘概览 ----
  function loadDiskInfo() {
    send("diskinfo").then(function (res) {
      if (!res || !res.ok || !res.drives) return;
      diskCardsEl.innerHTML = "";
      res.drives.forEach(function (d) {
        var total = d.total, free = d.free;
        var used = total - free;
        var pct = total ? Math.round(used / total * 100) : 0;
        var card = document.createElement("div");
        card.className = "disk-card";
        card.innerHTML =
          "<div class='disk-top'><span class='disk-label'>" + d.drive + ": 盘空间</span>" +
          "<span class='disk-nums'>" + fmtBytes(used) + " <small>/ " + fmtBytes(total) + " 已用</small></span></div>" +
          "<div class='disk-bar'><div class='disk-bar-used' style='width:" + pct + "%'></div></div>" +
          "<div class='disk-legend'><span>已用 " + pct + "%</span><span>剩余 " + fmtBytes(free) + "</span></div>";
        diskCardsEl.appendChild(card);
      });
    });
  }

  // ---- 计划任务（占位，UI 已含开关，完整实现在后续）----
  function loadConfig() {
    send("getconfig").then(function (res) {
      if (res && res.ok) {
        renderWhitelist(res.whitelist);
        renderSchedule(res.schedule);
      }
    });
    send("gethistory").then(function (res) {
      if (res && res.ok) renderHistory(res.entries);
    });
    loadDiskInfo();
  }


  function showCleanStatus(msg, cls) {
    if (!cleanStatusEl) return;
    cleanStatusEl.textContent = msg;
    cleanStatusEl.className = "clean-status " + (cls || "");
    setTimeout(function () {
      cleanStatusEl.textContent = "";
      cleanStatusEl.className = "clean-status";
    }, 8000);
  }

  // ---- 计划任务 ----
  function renderSchedule(sched) {
    if (!sched) return;
    schedEnabled.checked = !!sched.enabled;
    schedFreq.value = sched.freq || "weekly";
    schedTime.value = sched.time || "03:00";
    schedState.textContent = sched.enabled ? "已启用" : "已停用";
    schedState.className = "sched-state" + (sched.enabled ? " on" : "");
  }

  function setSchedStatus(msg, cls) {
    schedStatus.textContent = msg;
    schedStatus.className = "sched-status" + (cls ? " " + cls : "");
  }

  function toggleSchedule() {
    var enabled = schedEnabled.checked;
    var freq = schedFreq.value;
    var time = schedTime.value;
    if (enabled) {
      setSchedStatus("正在注册计划任务...", "");
      send("schedule", { freq: freq, time: time }).then(function (res) {
        if (res && res.ok) {
          renderSchedule(res.schedule);
          setSchedStatus("已注册：每" + (freq === "daily" ? "天" : "周") + " " + time + " 自动清理", "ok");
        } else {
          schedEnabled.checked = false;
          setSchedStatus("注册失败：" + (res && res.error || "未知错误") + "（需管理员权限）", "err");
        }
      });
    } else {
      send("unschedule").then(function (res) {
        if (res && res.ok) {
          renderSchedule(res.schedule);
          setSchedStatus("已停用计划任务", "ok");
        } else {
          schedEnabled.checked = true;
          setSchedStatus("停用失败：" + (res && res.error || "未知错误"), "err");
        }
      });
    }
  }

  // ---- selftest ----
  function runSelfTest() {
    var results = { total: false, checks: [] };
    function check(name, pass, detail) {
      results.checks.push({ name: name, pass: pass, detail: detail || "" });
    }
    check("dom-render", !!(document.getElementById("scanBtn") && document.getElementById("categories")));
    send("scan", { categories: ["temp"] }).then(function (res) {
      check("scan-ipc", res && res.ok === true, res && res.error);
      send("diskinfo").then(function (res2) {
        check("diskinfo-ipc", res2 && res2.ok === true && res2.drives && res2.drives.length > 0, res2 && res2.error);
        results.total = results.checks.every(function (c) { return c.pass; });
        window.ipc.postMessage(JSON.stringify({ action: "selftest", result: results }));
      });
    });
  }

  // ---- 事件 ----
  scanBtn.addEventListener("click", scan);
  cleanBtn.addEventListener("click", requestClean);
  smartBtn.addEventListener("click", smartClean);
  historyBtn.addEventListener("click", openHistoryModal);
  confirmOk.addEventListener("click", doClean);
  confirmCancel.addEventListener("click", function () { confirmModal.classList.add("hidden"); });
  historyClose.addEventListener("click", function () { historyModal.classList.add("hidden"); });
  wlAddBtn.addEventListener("click", function () {
    var v = wlInput.value.trim();
    if (!v) return;
    send("addwhitelist", { path: v }).then(function (res) {
      if (res && res.ok) { renderWhitelist(res.whitelist); wlInput.value = ""; }
    });
  });
  wlInput.addEventListener("keydown", function (e) {
    if (e.key === "Enter") wlAddBtn.click();
  });
  schedEnabled.addEventListener("change", toggleSchedule);
  schedSave.addEventListener("click", function () {
    if (!schedEnabled.checked) {
      setSchedStatus("请先启用定时清理", "err");
      return;
    }
    send("schedule", { freq: schedFreq.value, time: schedTime.value }).then(function (res) {
      if (res && res.ok) {
        renderSchedule(res.schedule);
        setSchedStatus("已更新：每" + (schedFreq.value === "daily" ? "天" : "周") + " " + schedTime.value + " 自动清理", "ok");
      } else {
        setSchedStatus("更新失败：" + (res && res.error || "未知错误"), "err");
      }
    });
  });

  // ---- 初始化 ----
  renderCategories();
  updateCleanBtn();
  loadConfig();

  if (window.location.search.indexOf("selftest=1") !== -1 || window.__SELFTEST__) {
    runSelfTest();
  }
})();