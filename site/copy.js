(function () {
  const copyIcon =
    '<svg class="icon" xmlns="http://www.w3.org/2000/svg" width="24" height="24" fill="currentColor" viewBox="0 -960 960 960" aria-hidden="true" focusable="false"><path d="M280-240v-640h520v640H280Zm80-80h360v-480H360v480ZM120-80v-640h80v560h440v80H120Zm240-240v-480 480Z"/></svg>';
  const doneIcon =
    '<svg class="icon" xmlns="http://www.w3.org/2000/svg" width="24" height="24" fill="currentColor" viewBox="0 -960 960 960" aria-hidden="true" focusable="false"><path d="M382-240 154-468l57-57 171 171 367-367 57 57-424 424Z"/></svg>';

  function fallback(code) {
    const range = document.createRange();
    const selection = getSelection();
    range.selectNodeContents(code);
    selection.removeAllRanges();
    selection.addRange(range);
    const done = document.execCommand && document.execCommand("copy");
    return done ? Promise.resolve() : Promise.reject();
  }

  function write(code) {
    if (navigator.clipboard && window.isSecureContext) return navigator.clipboard.writeText(code.textContent);
    return fallback(code);
  }

  function show(button, text, icon) {
    button.innerHTML = icon + "<span>" + text + "</span>";
  }

  function attach(block) {
    const code = block.querySelector("code");
    const button = document.createElement("button");
    button.type = "button";
    button.className = "copy";
    button.setAttribute("aria-live", "polite");
    show(button, "Copy", copyIcon);
    button.addEventListener("click", function () {
      write(code)
        .then(() => show(button, "Copied", doneIcon))
        .catch(() => show(button, "Select and copy", copyIcon))
        .then(() => setTimeout(() => show(button, "Copy", copyIcon), 2000));
    });
    block.append(button);
  }

  document.querySelectorAll(".cmd").forEach(attach);
})();
