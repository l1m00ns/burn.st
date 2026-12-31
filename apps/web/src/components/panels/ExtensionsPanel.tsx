"use client";

import { useRef, useState } from "react";
import { FileJson, Play, Upload } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card, CardHeader } from "@/components/ui/Card";
import { analyzeManifest, type ExtensionReport } from "@/lib/extension-report";
import { cn } from "@/lib/cn";

import { PanelFrame, PanelNote } from "./PanelFrame";

const SAMPLE_MANIFEST = `{
  "manifest_version": 3,
  "name": "News Tidy (Chrome MV3 sample)",
  "version": "1.0.0",
  "description": "Hides clutter on news pages, blocks a few ad hosts with declarativeNetRequest and stores reading preferences.",
  "permissions": ["storage", "scripting", "declarativeNetRequest", "webRequest", "webRequestBlocking"],
  "host_permissions": ["<all_urls>"],
  "background": { "service_worker": "background.js", "type": "module" },
  "action": { "default_title": "News Tidy", "default_popup": "popup.html", "default_icon": { "16": "icon16.png" } },
  "content_scripts": [
    {
      "matches": ["https://*/*", "http://*/*"],
      "js": ["content.js"],
      "css": ["content.css"],
      "run_at": "document_idle"
    }
  ],
  "commands": { "toggle-tidy": { "suggested_key": { "default": "Alt+Shift+T" } } }
}`;

function PermRow({ label, items, tone }: { label: string; items: string[]; tone: "success" | "warning" | "danger" }) {
  if (items.length === 0) return null;
  return (
    <div className="border-b border-line/70 py-2.5 first:pt-0 last:border-b-0 last:pb-0">
      <div className="mb-1.5 flex items-center gap-2">
        <Badge tone={tone}>{label}</Badge>
        <span className="font-mono text-[10px] text-muted">{items.length}</span>
      </div>
      <div className="flex flex-wrap gap-1">
        {items.map((p) => (
          <code key={p} className="rounded-[4px] border border-line bg-bg px-1.5 py-0.5 font-mono text-[10.5px] text-ink/90">
            {p}
          </code>
        ))}
      </div>
    </div>
  );
}

function ReportView({ report }: { report: ExtensionReport }) {
  const pct = Math.round(report.completeness * 100);
  return (
    <Card tone={report.fullySupported ? "success" : pct >= 60 ? "warning" : "danger"}>
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="truncate text-[13px] font-semibold leading-5 text-ink">{report.name}</div>
          <div className="mt-0.5 font-mono text-[10.5px] text-muted">
            v{report.version} · {report.source} · manifest v{report.manifestVersion}
          </div>
        </div>
        <div className="shrink-0 text-right">
          <div className="font-mono text-[22px] font-medium leading-6 tabular-nums text-ink">{pct}%</div>
          <div className="mono-label">compatibilité</div>
        </div>
      </div>

      <div className="mt-3 h-1.5 overflow-hidden rounded-full bg-raised" aria-hidden="true">
        <div
          className={cn("h-full rounded-full", report.fullySupported ? "bg-success" : "bg-accent")}
          style={{ width: `${pct}%` }}
        />
      </div>

      <div className="mt-3">
        <PermRow label="Supportées" items={report.full} tone="success" />
        <PermRow label="Partielles" items={report.partial} tone="warning" />
        <PermRow label="Non supportées" items={report.unsupported} tone="danger" />
        <PermRow label="Clés non converties" items={report.unconvertedKeys} tone="warning" />
        <PermRow label="Clés ignorées" items={report.droppedKeys} tone="danger" />
        {report.hostPermissions.length > 0 ? (
          <PermRow label="Hôtes" items={report.hostPermissions} tone="success" />
        ) : null}
      </div>

      {report.warnings.length > 0 ? (
        <ul className="mt-3 space-y-1.5 border-t border-line pt-3">
          {report.warnings.map((w) => (
            <li key={w} className="flex gap-2 text-[11px] leading-4 text-muted">
              <span className="mt-[6px] h-1 w-1 shrink-0 rounded-full bg-warning" aria-hidden="true" />
              <span>{w}</span>
            </li>
          ))}
        </ul>
      ) : null}

      <p className="mt-3 text-[10.5px] leading-4 text-muted">
        Estimation déclarative : les fichiers du paquet (scripts, service worker, règles DNR) ne sont pas exécutés.
      </p>
    </Card>
  );
}

export function ExtensionsPanel() {
  const [text, setText] = useState(SAMPLE_MANIFEST);
  const [report, setReport] = useState<ExtensionReport | null>(null);
  const [error, setError] = useState("");
  const fileRef = useRef<HTMLInputElement>(null);

  const run = (source?: string) => {
    const result = analyzeManifest(source ?? text);
    if (result.error || !result.report) {
      setReport(null);
      setError(result.error ?? "Analyse impossible.");
      return;
    }
    setError("");
    setReport(result.report);
  };

  const loadFile = (file: File) => {
    const reader = new FileReader();
    reader.onload = () => {
      const content = String(reader.result ?? "");
      setText(content);
      run(content);
    };
    reader.onerror = () => setError("Lecture du fichier impossible.");
    reader.readAsText(file);
  };

  return (
    <PanelFrame title="Extensions" subtitle="Convertisseur Chrome / Firefox — burnst-ext">
      <div className="space-y-3">
        <PanelNote>
          Burn.st convertit les manifestes Chrome MV2/MV3 et Firefox en paquet <span className="font-mono">burnst-manifest.json</span>{" "}
          via la CLI Rust. Ce n'est pas un runtime complet : les API partielles et non supportées sont listées
          honnêtement ci-dessous.
        </PanelNote>

        <Card>
          <CardHeader
            title="Manifeste source"
            hint="Collez un manifest.json ou chargez un fichier. Un exemple Chrome MV3 est prérempli."
            right={<FileJson size={15} className="text-muted" />}
          />
          <textarea
            value={text}
            onChange={(e) => setText(e.target.value)}
            spellCheck={false}
            aria-label="Contenu du manifeste"
            className="scroll-thin field field-mono h-[190px] resize-y leading-4"
          />
          <div className="mt-2.5 flex flex-wrap items-center gap-2">
            <Button variant="primary" size="sm" onClick={() => run()}>
              <Play size={12} strokeWidth={2.2} />
              Analyser
            </Button>
            <Button variant="secondary" size="sm" onClick={() => fileRef.current?.click()}>
              <Upload size={12} strokeWidth={2.1} />
              Charger un fichier
            </Button>
            <input
              ref={fileRef}
              type="file"
              accept=".json,application/json"
              className="hidden"
              onChange={(e) => {
                const file = e.target.files?.[0];
                if (file) loadFile(file);
                e.target.value = "";
              }}
            />
            <button
              type="button"
              onClick={() => {
                setText(SAMPLE_MANIFEST);
                setReport(null);
                setError("");
              }}
              className="focus-ring ml-auto rounded-[4px] text-[11px] text-muted transition-colors hover:text-accent"
            >
              Réinitialiser l'exemple
            </button>
          </div>
          {error ? (
            <p className="mt-2.5 rounded-ui border border-danger/35 bg-danger-soft px-3 py-2 text-[11.5px] leading-4 text-danger">
              {error}
            </p>
          ) : null}
        </Card>

        {report ? <ReportView report={report} /> : null}

        <Card>
          <CardHeader title="Ce que fait le convertisseur" />
          <ol className="space-y-2 text-[11.5px] leading-4 text-muted">
            {[
              "Classe chaque permission : supportée, partielle, non supportée.",
              "Réécrit le manifeste en burnst-manifest.json et signale les clés sans équivalent.",
              "Copie les ressources, règles DNR et scripts ; ne simule pas les API manquantes.",
              "Conversion par lot disponible en CLI : burnst ext convert <source> <destination>.",
            ].map((line, i) => (
              <li key={line} className="flex gap-2.5">
                <span className="font-mono text-[10px] text-accent">0{i + 1}</span>
                <span className="min-w-0 flex-1">{line}</span>
              </li>
            ))}
          </ol>
        </Card>
      </div>
    </PanelFrame>
  );
}
