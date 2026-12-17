"""TavernBench: frozen labels and answers remain scoreable after the 37.2 upgrade."""

import gzip
import json
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tavernbench"))

from tavernbench import score  # noqa: E402

SET = ROOT / "tavernbench" / "data" / "eval"

RESULTS = ROOT / "tavernbench" / "results"


def test_released_answers_cover_their_tasks():
    ids = {json.loads(line)["id"] for line in open(SET / "prompts.jsonl", encoding="utf-8")}
    for table, n in (("eval", 368), ("tools", 144)):
        for f in sorted((RESULTS / table).glob("*/answers.jsonl")):
            rows = [json.loads(line) for line in open(f, encoding="utf-8")]
            got = [r["id"] for r in rows]
            assert len(got) == len(set(got)) and set(got) <= ids, f
            missing = n - len(got)
            assert missing == (1 if f.parent.name == "gemini-3.8-flash" else 0), f
            assert not any(r.get("error") for r in rows), f


def test_every_task_has_a_label_and_the_labels_score_themselves():
    prompts = [json.loads(line) for line in open(SET / "prompts.jsonl", encoding="utf-8")]
    labels = {d["id"]: d for d in map(json.loads, open(SET / "labels.jsonl", encoding="utf-8"))}
    assert len(prompts) == 368 and set(labels) == {p["id"] for p in prompts}
    for p in prompts:
        lab = labels[p["id"]]
        assert "labeller" not in (lab.get("meta") or {})
        if lab["scoring"] in ("exact", "set"):
            row = {"id": p["id"], "response": json.dumps({"answer": lab["answer"]})}
            assert score.score_answer(lab, row)[0] == 1, p["id"]


def test_historical_tool_states_are_rejected_by_the_37_2_engine():
    from tavernbench import engine as E
    from tavernbench.run_tools import TOOL_SCENARIOS, Session

    with gzip.open(SET / "states.jsonl.gz", "rt", encoding="utf-8") as f:
        states = {d["id"]: d for d in map(json.loads, f)}
    prompts = [json.loads(line) for line in open(SET / "prompts.jsonl", encoding="utf-8")]
    tool_ids = [p["id"] for p in prompts if p["scenario"] in TOOL_SCENARIOS]
    assert len(tool_ids) == 144 and all(i in states for i in tool_ids)
    spec = states[next(i for i in tool_ids if i.startswith("P1"))]
    # These snapshots describe the paper's older card table. Do not bypass the
    # fingerprint check; historical simulations need the original engine.
    with pytest.raises(ValueError, match="saved with another card table"):
        E.from_state(spec["state"])
    with pytest.raises(ValueError, match="saved with another card table"):
        Session(spec, sims=16).call("test_play", {"actions": []})
