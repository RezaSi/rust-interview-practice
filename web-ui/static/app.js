// Behavior for the challenge page. Everything the server sends back is put
// into the page as text, never as HTML.
(function () {
  "use strict";

  // Tabs: Challenge, Hints, Learning, Scoreboard.
  document.querySelectorAll(".tabs button").forEach(function (button) {
    button.addEventListener("click", function () {
      document.querySelectorAll(".tabs button").forEach(function (b) { b.classList.remove("active"); });
      document.querySelectorAll(".tab").forEach(function (t) { t.classList.remove("active"); });
      button.classList.add("active");
      var tab = document.getElementById("tab-" + button.dataset.tab);
      if (tab) tab.classList.add("active");
    });
  });

  var page = document.getElementById("challenge");
  if (!page) return;

  var challenge = page.dataset.challenge;
  var code = document.getElementById("code");
  var starter = document.getElementById("starter");
  var username = document.getElementById("username");
  var status = document.getElementById("status");
  var results = document.getElementById("results");
  var draftKey = "draft:" + challenge;

  function setStatus(text, kind) {
    status.textContent = text;
    status.className = kind || "";
  }

  function element(tag, text, className) {
    var node = document.createElement(tag);
    if (text !== undefined) node.textContent = text;
    if (className) node.className = className;
    return node;
  }

  function post(path, body) {
    return fetch(path, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body)
    }).then(function (response) {
      return response.json().then(function (json) {
        if (!response.ok) throw new Error(json.error || ("HTTP " + response.status));
        return json;
      });
    });
  }

  function busy(buttons, on) {
    buttons.forEach(function (button) { if (button) button.disabled = on; });
  }

  // The editor: Tab indents, Ctrl+Enter or Cmd+Enter runs the tests.
  code.addEventListener("keydown", function (event) {
    if (event.key === "Tab" && !event.shiftKey) {
      event.preventDefault();
      var start = code.selectionStart;
      code.setRangeText("    ", start, code.selectionEnd, "end");
    } else if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      runTests();
    }
  });

  // Unsaved work survives a reload.
  var draft = localStorage.getItem(draftKey);
  if (draft) code.value = draft;
  code.addEventListener("input", function () { localStorage.setItem(draftKey, code.value); });

  username.value = localStorage.getItem("username") || "";
  username.addEventListener("change", function () {
    localStorage.setItem("username", username.value.trim());
    loadSaved();
  });

  // Offer the saved solution when there's no draft.
  function loadSaved() {
    var name = username.value.trim();
    if (!name || localStorage.getItem(draftKey)) return;
    fetch("/api/submission?challenge=" + encodeURIComponent(challenge) + "&username=" + encodeURIComponent(name))
      .then(function (response) { return response.ok ? response.json() : null; })
      .then(function (json) {
        if (json && json.code) {
          code.value = json.code;
          setStatus("Loaded your saved solution.", "");
        }
      })
      .catch(function () {});
  }
  loadSaved();

  function showReport(report) {
    results.replaceChildren();
    if (report.timed_out || !report.compiled) {
      setStatus(report.timed_out ? "The tests took too long." : "It didn't compile, or the tests couldn't run.", "bad");
      results.appendChild(element("pre", report.output));
      return;
    }
    var total = report.passed + report.failed;
    if (report.failed === 0) {
      setStatus("All " + total + " tests passed.", "good");
    } else {
      setStatus(report.passed + " of " + total + " tests passed.", "bad");
    }
    var list = element("ul");
    report.tests.forEach(function (test) {
      list.appendChild(element("li", test.name, test.passed ? "passed" : "failed"));
    });
    results.appendChild(list);
    if (report.failed > 0) results.appendChild(element("pre", report.output));
  }

  var runButton = document.getElementById("run");
  function runTests() {
    if (runButton.disabled) return;
    busy([runButton], true);
    setStatus("Running the tests... the first build of a challenge takes a while.", "");
    results.replaceChildren();
    post("/api/run", { challenge: challenge, code: code.value })
      .then(showReport)
      .catch(function (error) { setStatus(error.message, "bad"); })
      .finally(function () { busy([runButton], false); });
  }
  runButton.addEventListener("click", runTests);

  document.getElementById("save").addEventListener("click", function () {
    var name = username.value.trim();
    if (!name) {
      setStatus("Enter your GitHub username first.", "bad");
      username.focus();
      return;
    }
    localStorage.setItem("username", name);
    post("/api/save", { challenge: challenge, username: name, code: code.value })
      .then(function (json) {
        localStorage.removeItem(draftKey);
        setStatus("Saved to " + json.path + ".", "good");
        results.replaceChildren(
          element("p", "When the tests pass, commit it and open a pull request:"),
          element("pre", "git add " + json.path + "\ngit commit -m \"Add a solution to " + challenge + "\"\ngit push")
        );
      })
      .catch(function (error) { setStatus(error.message, "bad"); });
  });

  document.getElementById("reset").addEventListener("click", function () {
    if (!confirm("Replace the editor's contents with the starter code?")) return;
    code.value = starter.value;
    localStorage.removeItem(draftKey);
    setStatus("Back to the starter code.", "");
    results.replaceChildren();
  });

  if (page.dataset.ai !== "on") return;

  var output = document.getElementById("ai-output");
  var aiButtons = ["ai-review", "ai-hint", "ai-questions"].map(function (id) { return document.getElementById(id); });

  function ask(path, extra, show) {
    busy(aiButtons, true);
    output.replaceChildren(element("p", "Asking... this can take a minute.", "muted"));
    var body = { challenge: challenge, code: code.value };
    Object.keys(extra).forEach(function (key) { body[key] = extra[key]; });
    post(path, body)
      .then(function (json) { output.replaceChildren(); show(json); })
      .catch(function (error) { output.replaceChildren(element("p", error.message, "muted")); })
      .finally(function () { busy(aiButtons, false); });
  }

  document.getElementById("ai-review").addEventListener("click", function () {
    ask("/api/ai/review", {}, function (review) {
      output.appendChild(element("p", review.summary));
      review.issues.forEach(function (issue) {
        var row = element("div", undefined, "issue");
        row.appendChild(element("span", issue.severity, "severity"));
        row.appendChild(document.createTextNode((issue.line ? "line " + issue.line + ": " : "") + issue.message));
        output.appendChild(row);
      });
      if (review.suggestions.length) {
        output.appendChild(element("h3", "Suggestions"));
        var list = element("ul");
        review.suggestions.forEach(function (s) { list.appendChild(element("li", s)); });
        output.appendChild(list);
      }
    });
  });

  document.getElementById("ai-hint").addEventListener("click", function () {
    var level = Number(document.getElementById("ai-level").value);
    ask("/api/ai/hint", { level: level }, function (json) {
      output.appendChild(element("pre", json.hint));
    });
  });

  document.getElementById("ai-questions").addEventListener("click", function () {
    ask("/api/ai/questions", {}, function (json) {
      var list = element("ol");
      json.questions.forEach(function (q) { list.appendChild(element("li", q)); });
      output.appendChild(list);
    });
  });
})();
