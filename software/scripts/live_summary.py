#!/usr/bin/env python3
"""Summarise an investigation record, for judging a live model run (issue #87).

    live_summary.py <record-dir>        # a directory holding journal.jsonl

It reads only the journal, which is the record. The output is what a person needs to say how a model
behaved without reading the whole transcript: how it ended, how many turns and tool calls it used, which
tool calls failed and why, whether it proposed a plan, whether the plan was approved and run, and what it
claimed. Standard library only.
"""
import collections
import json
import sys
from pathlib import Path


def main(argv):
    if len(argv) != 2:
        print(__doc__)
        return 2
    journal = Path(argv[1]) / "journal.jsonl"
    events = [json.loads(line) for line in journal.read_text().splitlines() if line.strip()]
    kinds = collections.Counter(e["kind"] for e in events)
    turns = kinds["model.request"] if "model.request" in kinds else kinds.get("model.requested", 0)
    calls = collections.Counter()
    failed = collections.Counter()
    notes = []
    findings = []
    plan = {"proposed": False, "approved": False}
    tasks = []
    ended = None
    for e in events:
        k, p = e["kind"], e["payload"]
        if k == "tool.requested":
            calls[p["name"]] += 1
        elif k == "tool.completed" and not p.get("ok", True):
            failed[(p["name"], p.get("class"))] += 1
        elif k == "host.note":
            notes.append(p.get("text", "")[:100])
        elif k == "plan.proposed":
            plan["proposed"] = True
        elif k == "plan.approved" or (k == "approval.decided" and p.get("decision") == "approve"):
            plan["approved"] = True
        elif k == "task.completed":
            tasks.append((p.get("task_id"), p.get("status")))
        elif k in ("session.ended", "investigation.ended"):
            ended = p
        if k == "tool.completed" and p.get("name") == "record_finding" and p.get("ok"):
            findings.append(p.get("text", ""))
    total_calls = sum(calls.values())
    print(f"events           {len(events)}")
    print(f"model turns      {turns}")
    print(f"tool calls       {total_calls}  ({dict(calls)})")
    print(f"failed calls     {sum(failed.values())}")
    for (name, cls), n in failed.most_common():
        print(f"  {n:3d} x {name}: {cls}")
    print(f"host notes       {len(notes)}")
    for n in notes:
        print(f"  - {n}")
    print(f"plan             proposed={plan['proposed']} approved={plan['approved']}")
    print(f"tasks run        {tasks if tasks else 'none'}")
    print(f"findings         {len(findings)}")
    summary = Path(argv[1]) / "investigation.json"
    if summary.is_file():
        check = json.loads(summary.read_text()).get("plan", {}).get("change_check")
        if check:
            runs = "; ".join(f"{r['command']} -> {'ok' if r['ok'] else r['said']}" for r in check["runs"])
            print(f"change check     {check['state']}  {runs}"[:300])
    if ended is not None:
        print(f"ended            {json.dumps(ended)[:200]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
