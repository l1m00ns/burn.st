"use client";

import { useState } from "react";
import { Check, Copy, Eye, EyeOff, KeyRound, Lock, LockOpen, RefreshCw, ShieldCheck } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card, CardHeader } from "@/components/ui/Card";
import { Toggle } from "@/components/ui/Toggle";
import { useBurnst } from "@/store/useBurnst";

import { PanelFrame, PanelNote } from "./PanelFrame";

const SETS = {
  lower: "abcdefghijklmnopqrstuvwxyz",
  upper: "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
  digits: "0123456789",
  symbols: "!@#$%^&*()-_=+[]{};:,.?/",
};

function randomIndex(max: number): number {
  const buf = new Uint32Array(1);
  const limit = Math.floor(0xffffffff / max) * max;
  let value = 0;
  do {
    crypto.getRandomValues(buf);
    value = buf[0];
  } while (value >= limit);
  return value % max;
}

function generatePassword(length: number, opts: { upper: boolean; digits: boolean; symbols: boolean }): string {
  let pool = SETS.lower;
  const required: string[] = [SETS.lower[randomIndex(26)]];
  if (opts.upper) {
    pool += SETS.upper;
    required.push(SETS.upper[randomIndex(26)]);
  }
  if (opts.digits) {
    pool += SETS.digits;
    required.push(SETS.digits[randomIndex(10)]);
  }
  if (opts.symbols) {
    pool += SETS.symbols;
    required.push(SETS.symbols[randomIndex(SETS.symbols.length)]);
  }
  const chars: string[] = [...required];
  while (chars.length < length) chars.push(pool[randomIndex(pool.length)]);
  for (let i = chars.length - 1; i > 0; i -= 1) {
    const j = randomIndex(i + 1);
    [chars[i], chars[j]] = [chars[j], chars[i]];
  }
  return chars.join("");
}

function Generator() {
  const pushToast = useBurnst((s) => s.pushToast);
  const [length, setLength] = useState(20);
  const [upper, setUpper] = useState(true);
  const [digits, setDigits] = useState(true);
  const [symbols, setSymbols] = useState(true);
  const [value, setValue] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const make = (opts?: { upper?: boolean; digits?: boolean; symbols?: boolean; length?: number }) => {
    const next = generatePassword(opts?.length ?? length, {
      upper: opts?.upper ?? upper,
      digits: opts?.digits ?? digits,
      symbols: opts?.symbols ?? symbols,
    });
    setValue(next);
    setCopied(false);
  };

  const copy = () => {
    if (!value) return;
    navigator.clipboard?.writeText(value).then(
      () => {
        setCopied(true);
        pushToast("Mot de passe copié — collez-le puis videz le presse-papiers.", "success");
        setTimeout(() => setCopied(false), 1600);
      },
      () => pushToast("Copie refusée par le navigateur.", "danger"),
    );
  };

  return (
    <Card>
      <CardHeader title="Générateur" hint="crypto.getRandomValues, jeu de caractères sans ambiguïté." />
      <div className="flex items-center gap-2 rounded-ui border border-line bg-bg px-3 py-2.5">
        <code className="scroll-none min-w-0 flex-1 overflow-x-auto whitespace-nowrap font-mono text-[12.5px] text-ink">
          {value ?? "— cliquez sur Générer —"}
        </code>
        <button
          type="button"
          onClick={copy}
          disabled={!value}
          aria-label="Copier le mot de passe"
          className="focus-ring flex h-7 w-7 shrink-0 items-center justify-center rounded-[6px] text-muted transition-colors hover:bg-raised hover:text-ink disabled:opacity-35"
        >
          {copied ? <Check size={13} strokeWidth={2.2} /> : <Copy size={13} strokeWidth={2} />}
        </button>
      </div>

      <div className="mt-3">
        <div className="flex items-center justify-between text-[11.5px]">
          <label htmlFor="vault-len" className="text-muted">
            Longueur
          </label>
          <span className="font-mono text-[11px] tabular-nums text-ink">{length} caractères</span>
        </div>
        <input
          id="vault-len"
          type="range"
          min={10}
          max={64}
          value={length}
          onChange={(e) => {
            const next = Number(e.target.value);
            setLength(next);
            if (value) make({ length: next });
          }}
          className="mt-2 w-full accent-[var(--accent)]"
        />
        <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-2">
          <Toggle checked={upper} onChange={(v) => { setUpper(v); if (value) make({ upper: v }); }} label="Majuscules" />
          <Toggle checked={digits} onChange={(v) => { setDigits(v); if (value) make({ digits: v }); }} label="Chiffres" />
          <Toggle checked={symbols} onChange={(v) => { setSymbols(v); if (value) make({ symbols: v }); }} label="Symboles" />
        </div>
      </div>

      <Button variant="primary" size="sm" className="mt-3.5 w-full" onClick={() => make()}>
        <RefreshCw size={13} strokeWidth={2.1} />
        {value ? "Régénérer" : "Générer"}
      </Button>
      <p className="mt-2 text-[10.5px] leading-4 text-muted">
        Le mot de passe reste dans la mémoire de cet onglet. Il n'est jamais écrit dans le stockage local.
      </p>
    </Card>
  );
}

function VaultDemo() {
  const unlocked = useBurnst((s) => s.vaultUnlocked);
  const unlockVault = useBurnst((s) => s.unlockVault);
  const lockVault = useBurnst((s) => s.lockVault);
  const pushToast = useBurnst((s) => s.pushToast);
  const [pass, setPass] = useState("");
  const [visible, setVisible] = useState(false);

  if (unlocked) {
    return (
      <Card tone="success">
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-start gap-2.5">
            <LockOpen size={17} className="mt-0.5 shrink-0 text-success" strokeWidth={2.1} />
            <div>
              <div className="flex items-center gap-2">
                <span className="text-[13px] font-semibold leading-5 text-ink">Coffre déverrouillé</span>
                <Badge tone="success">Session</Badge>
              </div>
              <p className="mt-0.5 text-[11.5px] leading-4 text-muted">
                État de démonstration : aucune entrée réelle n'est chargée dans cette console.
              </p>
            </div>
          </div>
          <Button variant="secondary" size="sm" onClick={() => { lockVault(); pushToast("Coffre verrouillé"); }}>
            <Lock size={12} strokeWidth={2.1} />
            Verrouiller
          </Button>
        </div>
        <dl className="mt-3.5 grid grid-cols-2 gap-2 border-t border-line pt-3 text-[11.5px]">
          {[
            ["Chiffrement", "XChaCha20-Poly1305"],
            ["Dérivation", "Argon2id"],
            ["Enveloppe (Windows)", "DPAPI"],
            ["Stockage des secrets", "aucun (démo)"],
          ].map(([k, v]) => (
            <div key={k} className="rounded-[6px] border border-line bg-bg px-2.5 py-2">
              <dt className="mono-label">{k}</dt>
              <dd className="mt-1 font-mono text-[11px] text-ink">{v}</dd>
            </div>
          ))}
        </dl>
      </Card>
    );
  }

  return (
    <Card tone="accent">
      <div className="flex items-center gap-2">
        <KeyRound size={16} className="text-accent" strokeWidth={2.1} />
        <span className="text-[13px] font-semibold leading-5 text-ink">Déverrouiller le coffre</span>
        <Badge tone="neutral" className="ml-auto">
          démo
        </Badge>
      </div>
      <p className="mt-1.5 text-[11.5px] leading-4 text-muted">
        Dans l'application de bureau, la phrase secrète dérive une clé Argon2id qui déchiffre l'entrée maîtresse.
        Ici, n'importe quelle saisie démontre le déverrouillage — rien n'est vérifié ni conservé.
      </p>
      <form
        className="mt-3 space-y-2.5"
        onSubmit={(e) => {
          e.preventDefault();
          if (!pass.trim()) return;
          setPass("");
          unlockVault();
          pushToast("Coffre déverrouillé (démonstration)", "success");
        }}
      >
        <div className="relative">
          <input
            type={visible ? "text" : "password"}
            value={pass}
            onChange={(e) => setPass(e.target.value)}
            placeholder="Phrase secrète de démonstration"
            aria-label="Phrase secrète de démonstration"
            autoComplete="off"
            className="field pr-10"
          />
          <button
            type="button"
            onClick={() => setVisible((v) => !v)}
            aria-label={visible ? "Masquer la phrase" : "Afficher la phrase"}
            className="focus-ring absolute right-1.5 top-1/2 flex h-7 w-7 -translate-y-1/2 items-center justify-center rounded-[6px] text-muted transition-colors hover:bg-raised hover:text-ink"
          >
            {visible ? <EyeOff size={14} /> : <Eye size={14} />}
          </button>
        </div>
        <Button type="submit" variant="primary" size="sm" className="w-full" disabled={!pass.trim()}>
          <LockOpen size={13} strokeWidth={2.1} />
          Déverrouiller (démonstration)
        </Button>
      </form>
    </Card>
  );
}

export function VaultPanel() {
  return (
    <PanelFrame title="Coffre" subtitle="Gestionnaire de mots de passe — burnst-vault">
      <div className="space-y-3">
        <PanelNote>
          Coffre expérimental. Le chiffrement réel (Argon2id + XChaCha20-Poly1305, enveloppe DPAPI sous Windows) vit
          dans le crate Rust <span className="font-mono">burnst-vault</span> ; cette console web n'en montre que
          l'interface et ne stocke aucun secret.
        </PanelNote>

        <VaultDemo />
        <Generator />

        <Card>
          <CardHeader title="Anti-RAT par conception" />
          <ul className="space-y-2 text-[11.5px] leading-4 text-muted">
            {[
              "Verrouillage automatique après inactivité dans l'application de bureau.",
              "Le presse-papiers n'est jamais lu par le gestionnaire ; seul l'utilisateur colle.",
              "Aucune télémétrie, aucune synchronisation cloud : le coffre reste un fichier local chiffré.",
              "Limite honnête : un logiciel malveillant déjà en mémoire avec droits utilisateur peut lire le coffre déverrouillé.",
            ].map((line) => (
              <li key={line} className="flex gap-2">
                <ShieldCheck size={12} className="mt-0.5 shrink-0 text-accent" strokeWidth={2} />
                <span>{line}</span>
              </li>
            ))}
          </ul>
        </Card>
      </div>
    </PanelFrame>
  );
}

