const toggle = document.getElementById("tidy");
const count = document.getElementById("count");

chrome.storage.local.get({ tidy: true, hiddenCount: 0 }).then((state) => {
  toggle.checked = state.tidy;
  count.textContent = state.hiddenCount + " éléments masqués";
});

toggle.addEventListener("change", async () => {
  await chrome.storage.local.set({ tidy: toggle.checked });
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (tab && tab.id !== undefined) {
    chrome.tabs.sendMessage(tab.id, { type: "news-tidy:toggle", tidy: toggle.checked }).catch(() => {});
  }
});
