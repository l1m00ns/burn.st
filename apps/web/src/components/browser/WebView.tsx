"use client";

import { NEWTAB_URL } from "@/lib/data";
import { useBurnst } from "@/store/useBurnst";

import { HomePage } from "./HomePage";
import { PhishOverlay } from "./PhishOverlay";
import { SimulatedPage, RiskBanner } from "../pages/SimulatedPages";

export function WebView() {
  const tabs = useBurnst((s) => s.tabs);
  const activeTabId = useBurnst((s) => s.activeTabId);
  const reloadTick = useBurnst((s) => s.reloadTick);
  const navigate = useBurnst((s) => s.navigate);
  const goHome = useBurnst((s) => s.goHome);
  const newTab = useBurnst((s) => s.newTab);
  const back = useBurnst((s) => s.back);

  const tab = tabs.find((t) => t.id === activeTabId) ?? tabs[0];
  if (!tab) return null;

  const isNewtab = tab.url === NEWTAB_URL;

  return (
    <div className="relative min-h-0 flex-1 overflow-hidden bg-bg">
      {tab.riskAccepted && !isNewtab ? <RiskBanner onBack={back} /> : null}
      <div className="relative h-full min-h-0">
        {isNewtab ? (
          <HomePage key={`${tab.id}-home`} />
        ) : (
          <SimulatedPage
            key={`${tab.id}-${reloadTick}`}
            url={tab.url}
            onOpen={(url) => navigate(url)}
            onHome={goHome}
            onNewTab={() => newTab()}
          />
        )}

        <PhishOverlay />
      </div>
    </div>
  );
}
