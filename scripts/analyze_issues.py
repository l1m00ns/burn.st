"""Analyse the downloaded Servo issue dump and write CSV + markdown summary."""
import collections
import csv
import json
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ISSUES_DIR = os.environ.get("BURNST_ISSUES_DIR") or os.path.join(os.path.dirname(ROOT), "data")
if not os.path.isdir(ISSUES_DIR):
    ISSUES_DIR = os.path.join(ROOT, "data")
SRC = os.path.join(ISSUES_DIR, "issues.jsonl")
OUT_CSV = os.path.join(ISSUES_DIR, "issues.csv")
OUT_MD = os.path.join(ISSUES_DIR, "SUMMARY.md")

issues = []
with open(SRC, encoding="utf-8") as f:
    for line in f:
        line = line.strip()
        if line:
            issues.append(json.loads(line))

issues.sort(key=lambda i: i["number"])

cols = ["number", "title", "state", "stateReason", "createdAt", "closedAt",
        "author", "labels", "assignees", "milestone", "comments", "reactions", "url"]
with open(OUT_CSV, "w", encoding="utf-8-sig", newline="") as f:
    w = csv.writer(f)
    w.writerow(cols)
    for i in issues:
        w.writerow([
            i["number"], i["title"], i["state"], i.get("stateReason") or "",
            i["createdAt"], i.get("closedAt") or "", i.get("author") or "",
            "; ".join(i["labels"]), "; ".join(i["assignees"]),
            i.get("milestone") or "", i["comments"], i["reactions"], i["url"],
        ])

opened = [i for i in issues if i["state"] == "OPEN"]
closed = [i for i in issues if i["state"] != "OPEN"]
by_year = collections.Counter(i["createdAt"][:4] for i in issues)
open_by_year = collections.Counter(i["createdAt"][:4] for i in opened)
labels_open = collections.Counter(l for i in opened for l in i["labels"])
labels_all = collections.Counter(l for i in issues for l in i["labels"])
gfi = sorted([i for i in opened if "good first issue" in [l.lower() for l in i["labels"]]],
             key=lambda i: i["number"])

lines = []
lines.append("# Servo issues — analyse complète\n")
lines.append(f"- Total téléchargé : **{len(issues)}** issues (numéros {issues[0]['number']} → {issues[-1]['number']})")
lines.append(f"- Ouvertes : **{len(opened)}** — Fermées : **{len(closed)}**")
reason = collections.Counter(i.get("stateReason") for i in closed)
lines.append("- Fermées par : " + ", ".join(f"{k}={v}" for k, v in reason.most_common()))
lines.append("\n## Issues par année de création\n")
lines.append("| Année | Créées | Encore ouvertes |")
lines.append("|---|---:|---:|")
for y in sorted(by_year):
    lines.append(f"| {y} | {by_year[y]} | {open_by_year.get(y, 0)} |")

lines.append("\n## Top 25 labels (issues ouvertes)\n")
lines.append("| Label | Ouvertes | Total |")
lines.append("|---|---:|---:|")
for lab, n in labels_open.most_common(25):
    lines.append(f"| {lab} | {n} | {labels_all[lab]} |")

lines.append(f"\n## 'good first issue' ouvertes ({len(gfi)})\n")
for i in gfi:
    lines.append(f"- #{i['number']} — {i['title']} ({i['url']})")

lines.append("\n## Répartition par area-* (issues ouvertes)\n")
areas = [(l, n) for l, n in labels_open.items() if l.startswith("A-")]
for lab, n in sorted(areas, key=lambda x: -x[1]):
    lines.append(f"- {lab}: {n}")

with open(OUT_MD, "w", encoding="utf-8") as f:
    f.write("\n".join(lines) + "\n")

print(f"issues={len(issues)} open={len(opened)} closed={len(closed)} gfi={len(gfi)}")
print(f"wrote {OUT_CSV} and {OUT_MD}")
