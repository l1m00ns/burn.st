// Content script: marks noisy page elements so content.css can hide them.
(() => {
  const SELECTORS = [".advert", ".sponsored", "[data-promo]", ".newsletter-popup", ".cookie-wall"];
  let tidied = false;

  function applyTidy(tidy) {
    tidied = tidy;
    let hidden = 0;
    for (const selector of SELECTORS) {
      for (const element of document.querySelectorAll(selector)) {
        if (tidy) {
          element.setAttribute("data-news-tidy-hidden", "1");
          hidden += 1;
        } else {
          element.removeAttribute("data-news-tidy-hidden");
        }
      }
    }
    document.documentElement.dataset.newsTidy = tidy ? "on" : "off";
    chrome.storage.local.set({ hiddenCount: hidden });
  }

  chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
    if (message && message.type === "news-tidy:toggle") {
      applyTidy(Boolean(message.tidy));
      sendResponse({ ok: true, tidied });
    }
  });

  chrome.storage.local.get({ tidy: true }, (state) => applyTidy(Boolean(state.tidy)));
})();
