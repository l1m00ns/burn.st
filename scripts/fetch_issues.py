"""Download every issue (open + closed) of servo/servo via the GitHub GraphQL API.

Writes one JSON object per line to data/issues.jsonl, resumable (skips numbers
already present). Run from D:\\Telechargements\\Servo.
"""
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ISSUES_DIR = os.environ.get("BURNST_ISSUES_DIR") or os.path.join(os.path.dirname(ROOT), "data")
if not os.path.isdir(ISSUES_DIR):
    ISSUES_DIR = os.path.join(ROOT, "data")
OUT = os.path.join(ISSUES_DIR, "issues.jsonl")
os.makedirs(os.path.dirname(OUT), exist_ok=True)

TOKEN = subprocess.check_output(["gh", "auth", "token"], text=True).strip()

QUERY = """
query($cursor: String) {
  repository(owner: "servo", name: "servo") {
    issues(first: 100, after: $cursor, orderBy: {field: CREATED_AT, direction: ASC}) {
      pageInfo { hasNextPage endCursor }
      totalCount
      nodes {
        number title state stateReason createdAt updatedAt closedAt url
        author { login }
        labels(first: 40) { nodes { name } }
        assignees(first: 10) { nodes { login } }
        milestone { title }
        comments { totalCount }
        reactions { totalCount }
        body
      }
    }
  }
}
"""


def graphql(cursor):
    payload = json.dumps({"query": QUERY, "variables": {"cursor": cursor}}).encode()
    req = urllib.request.Request(
        "https://api.github.com/graphql",
        data=payload,
        headers={
            "Authorization": f"bearer {TOKEN}",
            "Content-Type": "application/json",
            "User-Agent": "burnst-issue-export",
        },
    )
    for attempt in range(6):
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                data = json.load(r)
            if "errors" in data and data.get("data") is None:
                raise RuntimeError(data["errors"])
            return data
        except (urllib.error.HTTPError, urllib.error.URLError, TimeoutError, RuntimeError) as e:
            wait = 5 * (attempt + 1)
            print(f"  retry {attempt + 1} after error: {e} (sleep {wait}s)", flush=True)
            time.sleep(wait)
    raise SystemExit("too many retries")


def flatten(node):
    return {
        "number": node["number"],
        "title": node["title"],
        "state": node["state"],
        "stateReason": node.get("stateReason"),
        "createdAt": node["createdAt"],
        "updatedAt": node["updatedAt"],
        "closedAt": node.get("closedAt"),
        "url": node["url"],
        "author": (node.get("author") or {}).get("login"),
        "labels": [l["name"] for l in node["labels"]["nodes"]],
        "assignees": [a["login"] for a in node["assignees"]["nodes"]],
        "milestone": (node.get("milestone") or {}).get("title"),
        "comments": node["comments"]["totalCount"],
        "reactions": node["reactions"]["totalCount"],
        "body": node.get("body") or "",
    }


def main():
    done = set()
    if os.path.exists(OUT):
        with open(OUT, encoding="utf-8") as f:
            for line in f:
                try:
                    done.add(json.loads(line)["number"])
                except Exception:
                    pass
    print(f"already have {len(done)} issues", flush=True)

    cursor = None
    page = 0
    total = None
    while True:
        data = graphql(cursor)["data"]["repository"]["issues"]
        total = data["totalCount"]
        nodes = [n for n in data["nodes"] if n is not None and n["number"] not in done]
        with open(OUT, "a", encoding="utf-8") as f:
            for n in nodes:
                f.write(json.dumps(flatten(n), ensure_ascii=False) + "\n")
        page += 1
        n_seen = len(done) + len(nodes)
        print(f"page {page}: +{len(nodes)} -> {n_seen}/{total}", flush=True)
        if not data["pageInfo"]["hasNextPage"]:
            break
        cursor = data["pageInfo"]["endCursor"]
    print(f"DONE: {total} issues in {OUT}", flush=True)


if __name__ == "__main__":
    main()
