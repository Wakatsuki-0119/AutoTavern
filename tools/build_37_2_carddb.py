"""Build the 37.2 (Season 15: Warped Empire) card table for TavernGym.

Place the unmodified parent card table at tools/data/cards_37_0_2.json,
the 37.2 Blizzard API snapshots at tools/data/blz_37_2/{cards_en,cards_zh}.json,
and the 37.2 patch notes at tools/data/blz_37_2/patch_37_2_en.txt.
The checked-in tools/data/hsdata_37_2/id_map_37_2.json maps new cards to their
canonical 37.2 client string IDs. See docs/PATCH_37.2.md for provenance.

The first 3,983 existing cards keep their array indices. New cards are appended,
including the two 37.2-client-verified golden forms at indices 4,284 and 4,285.
"""

from __future__ import annotations

import html
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE_PATH = ROOT / "tools" / "data" / "cards_37_0_2.json"
BLZ_EN_PATH = ROOT / "tools" / "data" / "blz_37_2" / "cards_en.json"
BLZ_ZH_PATH = ROOT / "tools" / "data" / "blz_37_2" / "cards_zh.json"
NOTES_PATH = ROOT / "tools" / "data" / "blz_37_2" / "patch_37_2_en.txt"
OUT_PATH = ROOT / "crates" / "taverngym" / "data" / "cards.json"

RACE_BY_ID = {
    11: "UNDEAD",
    14: "MURLOC",
    15: "DEMON",
    17: "MECHANICAL",
    18: "ELEMENTAL",
    20: "BEAST",
    23: "PIRATE",
    24: "DRAGON",
    26: "ALL",
    43: "QUILBOAR",
    92: "NAGA",
    126: "ABERRATION",
}

# Only keywords actually printed/used on the card itself (not merely referenced in text).
# We combine Blizzard keywordIds with text checks so keywords like TAUNT/DIVINE_SHIELD/REBORN
# referenced in "give a minion Taunt" are NOT mistakenly added as innate minion keywords.
TEXT_INNATE_KW_PATTERNS = [
    ("TAUNT", r"^(?:(?:Divine Shield|Windfury|Reborn|Venomous|Poisonous|Stealth|Magnetic|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Taunt\b"),
    ("DIVINE_SHIELD", r"^(?:(?:Taunt|Windfury|Reborn|Venomous|Poisonous|Stealth|Magnetic|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Divine Shield\b"),
    ("WINDFURY", r"^(?:(?:Taunt|Divine Shield|Reborn|Venomous|Poisonous|Stealth|Magnetic|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Windfury\b"),
    ("REBORN", r"^(?:(?:Taunt|Divine Shield|Windfury|Venomous|Poisonous|Stealth|Magnetic|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Reborn\b"),
    ("VENOMOUS", r"^(?:(?:Taunt|Divine Shield|Windfury|Reborn|Poisonous|Stealth|Magnetic|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Venomous\b"),
    ("POISONOUS", r"^(?:(?:Taunt|Divine Shield|Windfury|Reborn|Venomous|Stealth|Magnetic|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Poisonous\b"),
    ("STEALTH", r"^(?:(?:Taunt|Divine Shield|Windfury|Reborn|Venomous|Poisonous|Magnetic|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Stealth\b"),
    ("MAGNETIC", r"^(?:(?:Taunt|Divine Shield|Windfury|Reborn|Venomous|Poisonous|Stealth|Resilient|Deity(?:\s*\(\d+\))?)[,.\s]*)*Magnetic\b"),
    ("RESILIENT", r"^(?:(?:Taunt|Divine Shield|Windfury|Reborn|Venomous|Poisonous|Stealth|Magnetic|Deity(?:\s*\(\d+\))?)[,.\s]*)*Resilient\b"),
]

TAG_RE = re.compile(r"<[^>]+>")


def clean_html(t: str) -> str:
    t = TAG_RE.sub("", t or "").replace("[x]", "").replace("\xa0", " ")
    t = html.unescape(t)
    t = t.replace("-\n", "- ").replace("\n", " ")
    return re.sub(r" {2,}", " ", t).strip()


def extract_races(b: dict) -> list[str]:
    ids = []
    if b.get("minionTypeId"):
        ids.append(b["minionTypeId"])
    for x in b.get("multiTypeIds") or []:
        if x not in ids:
            ids.append(x)
    out = []
    for x in ids:
        r = RACE_BY_ID.get(x)
        if r and r not in out:
            out.append(r)
    return out


def extract_subset_tribes(b: dict) -> list[str]:
    bg = b.get("battlegrounds") or {}
    out = []
    for x in bg.get("subsetTribes") or []:
        r = RACE_BY_ID.get(x)
        if r and r != "ALL" and r not in out:
            out.append(r)
    return out


def infer_keywords(kind: str, text: str, b: dict) -> list[str]:
    kws: set[str] = set()
    kw_ids = set(b.get("keywordIds") or [])
    if kind == "minion":
        for kw_name, pat in TEXT_INNATE_KW_PATTERNS:
            if re.search(pat, text):
                kws.add(kw_name)
        if "Battlecry:" in text or "Battlecry and" in text or "Battlecry," in text:
            kws.add("BATTLECRY")
        if "Deathrattle:" in text or "and Deathrattle:" in text or ", Deathrattle," in text:
            kws.add("DEATHRATTLE")
        if "Rally:" in text or "and Rally:" in text:
            kws.add("BACON_RALLY")
        if "Avenge (" in text:
            kws.add("AVENGE")
        if "Start of Combat:" in text:
            kws.add("START_OF_COMBAT")
        if "At the end of your turn," in text:
            kws.add("END_OF_TURN_TRIGGER")
        if "Mission:" in text or 443 in kw_ids:
            kws.add("MISSION")
        if "Choose One" in text:
            kws.add("CHOOSE_ONE")
    if "Discover " in text:
        kws.add("DISCOVER")
    return sorted(kws)


def parse_patch_notes(path: Path) -> dict:
    lines = [l.strip() for l in path.read_text(encoding="utf-8").splitlines() if l.strip()]

    def slice_sec(start: str, end: str) -> list[str]:
        i = lines.index(start) + 1
        j = lines.index(end, i)
        return lines[i:j]

    def parse_pairs(start: str, end: str) -> dict[str, str]:
        seg = slice_sec(start, end)
        out = {}
        for k in range(0, len(seg), 2):
            out[seg[k]] = seg[k + 1]
        return out

    def parse_changed_names(start: str, end: str) -> list[str]:
        seg = slice_sec(start, end)
        return [x for x in seg if not x.startswith(("Old:", "OId:", "New:", "Dev Comment:", "Golden "))]

    return {
        "removed_minions": set(slice_sec("Removed Minions", "New Minions")),
        "new_minions": parse_pairs("New Minions", "Returning Minions"),
        "returning_minions": set(slice_sec("Returning Minions", "Returning Minions with Changes")),
        "returning_minions_changed": set(parse_changed_names("Returning Minions with Changes", "Changed Minions")),
        "changed_minions": set(parse_changed_names("Changed Minions", "Tavern Spells")),
        "removed_spells": set(slice_sec("Removed Tavern Spells", "New Tavern Spells")),
        "new_spells": parse_pairs("New Tavern Spells", "Returning Tavern Spells"),
        "returning_spells": set(slice_sec("Returning Tavern Spells", "Returning Tavern Spells with Changes")),
        "returning_spells_changed": set(parse_changed_names("Returning Tavern Spells with Changes", "Timewarped Tavern")),
        "removed_minor_tw": set(slice_sec("Removed from Minor Timewarp", "New to Minor Timewarp")),
        "new_minor_tw": parse_pairs("New to Minor Timewarp", "Returning to Minor Timewarp"),
        "returning_minor_tw": set(slice_sec("Returning to Minor Timewarp", "Returning to Minor Timewarp with Changes")),
        "returning_minor_tw_changed": set(parse_changed_names("Returning to Minor Timewarp with Changes", "Major Timewarp")),
        "removed_major_tw": set(slice_sec("Removed from Major Timewarp", "New to Major Timewarp")),
        "new_major_tw": parse_pairs("New to Major Timewarp", "Returning to Major Timewarp"),
        "returning_major_tw": set(slice_sec("Returning to Major Timewarp", "Returning to Major Timewarp with Changes")),
        "returning_major_tw_changed": set(parse_changed_names("Returning to Major Timewarp with Changes", "Trinkets")),
        "removed_lesser_trinkets": set(slice_sec("Removed Lesser Trinkets", "Removed Greater Trinkets")),
        "removed_greater_trinkets": set(slice_sec("Removed Greater Trinkets", "Returning Lesser Trinkets")),
        "returning_lesser_trinkets": set(slice_sec("Returning Lesser Trinkets", "Functionality Update")),
    }


def strip_desc_prefix(desc: str) -> str:
    """Strip '[Tier X] A/H.' or 'Race [Tier X] A/H.' or '[X Cost. Tier Y]' prefix from Patch Notes text."""
    # Minion: "Pirate [Tier 2] 1/7. Mission: ..." or "[Tier 5] 6/6. At the end..."
    m = re.match(r"^(?:[A-Za-z]+\s+)?\[Tier\s+\d+\]\s+\d+/\d+\.\s*(.*)$", desc)
    if m:
        return m.group(1).strip()
    # Spell: "[3 Cost. Tier 5] Get all 4..."
    m = re.match(r"^\[\d+\s+Cost\.\s*Tier\s+\d+\]\s*(.*)$", desc)
    if m:
        return m.group(1).strip()
    # Timewarp minion: "[2 Cost] 5/6. Activate..."
    m = re.match(r"^\[\d+\s+Cost\]\s+\d+/\d+\.\s*(.*)$", desc)
    if m:
        return m.group(1).strip()
    # Timewarp spell: "[1 Cost] Gain 2 Gold..."
    m = re.match(r"^\[\d+\s+Cost\]\s*(.*)$", desc)
    if m:
        return m.group(1).strip()
    return desc.strip()


def has_blank_template(text: str) -> bool:
    return bool(
        re.search(r"\+\s+/\+\s+", text)
        or re.search(r"\(\s+\)", text)
        or re.search(r"Cast\s+random", text)
        or re.search(r"spend\s+Gold", text)
        or re.search(r"获得\+\s*/\+\s*", text)
        or re.search(r"施放\s*个随机", text)
    )


# Exact verified Chinese texts where Blizzard web API omits template numerals (matches official Patch 37.2 numbers).
ZH_TEMPLATE_FIXES = {
    135223: "使一个随从获得+3/+3。如果该随从是元素，还会使其获得嘲讽，直到下个回合。",
    135224: "使一个随从获得+4/+4。如果该随从是元素，还会使其获得复生，直到下个回合。",
    135225: "使一个随从获得+5/+5。如果该随从是元素，还会使其获得风怒，直到下个回合。",
    135222: "使一个随从获得+6/+6。如果该随从是元素，还会使其获得圣盾，直到下个回合。",
    136015: "使你的龙获得“在你的回合结束时，获得+2/+2。”",
    136104: "在本局对战中，你的野兽拥有+1/+1（无论它们在哪）。",
    136070: "选择一个随从，随机施放2个酒馆法术（尽可能以该随从为目标）。",
    135981: "复生。激活（0）：弃置一张牌，使你最左边的畸变怪获得复生，直到下个回合。",
    135982: "复生。激活（0）：弃置一张牌，使你最左边的2个畸变怪获得复生，直到下个回合。",
    134587: "在你花掉5枚铸币后，获得一个随机额外关键词，直到下个回合。（还剩5枚！）",
    134588: "在你花掉5枚铸币后，获得2个随机额外关键词，直到下个回合。（还剩5枚！）",
}

# Verified English fixes ONLY for cards whose Blizzard web API text drops Activate(0)/Gold
# or shifts the second script-data numeral into Activate(...). Every key is verified against
# blz_en[str(dbf)]["name"] in build().
EN_TEMPLATE_FIXES: dict[int, tuple[str, str]] = {
    134587: ("Brutal Bristlethorn", "After you spend 5 Gold, gain a random Bonus Keyword until next turn. (5 left!)"),
    134588: ("Brutal Bristlethorn", "After you spend 5 Gold, gain two random Bonus Keywords until next turn. (5 left!)"),
    135242: ("Graveyard Skulker", "Activate (0): Destroy another friendly Undead to gain 2 Gold."),
    135243: ("Graveyard Skulker", "Activate (0): Destroy another friendly Undead to gain 4 Gold."),
    135479: ("Squirky", "Activate (0): Choose a Tavern spell in your hand that gives stats. It gives an extra +3/+3."),
    135480: ("Squirky", "Activate (0): Choose a Tavern spell in your hand that gives stats. It gives an extra +6/+6."),
    135904: ("Timewarped Flat Tusk", "Whenever you spend 5 Gold, this plays a Blood Gem on all your Quilboar. (5 Gold left!)"),
    135905: ("Timewarped Flat Tusk", "Whenever you spend 5 Gold, this plays two Blood Gems on all your Quilboar. (5 Gold left!)"),
    135962: ("Timewarped Avalanche Caller", "Activate (0): Sell a friendly minion to gain its Bonus Keywords and stats."),
    135963: ("Timewarped Avalanche Caller", "Activate (0): Sell a friendly minion to gain its Bonus Keywords and double its stats."),
    135981: ("Faceless Necromancer", "Reborn. Activate (0): Discard a card to give your left-most Aberration Reborn until next turn."),
    135982: ("Faceless Necromancer", "Reborn. Activate (0): Discard a card to give your 2 left-most Aberrations Reborn until next turn."),
    136016: ("Timewarped Graverobber", "Activate (0): Destroy another friendly minion to gain \"Deathrattle: Summon that minion\" until next turn."),
    136017: ("Timewarped Graverobber", "Activate (0): Destroy another friendly minion to gain \"Deathrattle: Summon 2 copies of that minion\" until next turn."),
    136018: ("Timewarped Mirror Mage", "Activate (0): Get a plain copy of a random friendly minion (except Timewarped minions)."),
    136019: ("Timewarped Mirror Mage", "Activate (0): Get 2 plain copies of a random friendly minion (except Timewarped minions)."),
    136053: ("Temple Keeper", "Activate (0): Give another minion 2 random Bonus Keywords until next turn."),
    136054: ("Temple Keeper", "Activate (0): Give another minion 4 random Bonus Keywords until next turn."),
    136067: ("Timewarped Murozond", "Activate (0): Discover a 2-Cost card from the Major Timewarp."),
    136069: ("Timewarped Murozond", "Activate (0): Discover two 2-Cost cards from the Major Timewarp."),
    136135: ("Timewarped Gem Smuggler", "Battlecry and Activate (0): This plays 2 Blood Gems on all your other minions."),
    136136: ("Timewarped Gem Smuggler", "Battlecry and Activate (0): This plays 4 Blood Gems on all your other minions."),
    136230: ("Timewarped Fruit Vendor", "Activate (0): Get 3 Tavern Dish Bananas."),
    136231: ("Timewarped Fruit Vendor", "Activate (0): Get 6 Tavern Dish Bananas."),
    136264: ("Timewarped Necromancer", "Reborn. Activate (0): Discard a card to give your left-most Aberration Reborn."),
    136265: ("Timewarped Necromancer", "Reborn. Activate (0): Discard a card to give your 2 left-most Aberrations Reborn."),
    136407: ("Timewarped Engineer", "Activate (3): Trigger all friendly end of turn effects."),
    136408: ("Timewarped Engineer", "Activate (3): Trigger all friendly end of turn effects twice."),
    136443: ("Timewarped Picky Eater", "Activate (0): Choose a minion in the Tavern. Consume it to gain its Bonus Keywords and stats."),
    136444: ("Timewarped Picky Eater", "Activate (0): Choose a minion in the Tavern. Consume it to gain its Bonus Keywords and double its stats."),
    136445: ("Timewarped Reverber Drake", "Activate (0): Cast Echoing Roar on this and another friendly minion."),
    136446: ("Timewarped Reverber Drake", "Activate (0): Cast Echoing Roar on this and another friendly minion twice."),
}


def build() -> None:
    base = json.loads(BASE_PATH.read_text(encoding="utf-8"))
    cards: list[dict] = base["cards"]
    blz_en: dict[str, dict] = json.loads(BLZ_EN_PATH.read_text(encoding="utf-8"))
    blz_zh: dict[str, dict] = json.loads(BLZ_ZH_PATH.read_text(encoding="utf-8"))
    notes = parse_patch_notes(NOTES_PATH)

    by_dbf = {c["dbf"]: c for c in cards}
    by_id = {c["id"]: c for c in cards}

    # Build lookup of patch-note texts for new cards
    note_text_by_name: dict[str, str] = {}
    for sec in ("new_minions", "new_spells", "new_minor_tw", "new_major_tw"):
        for name, desc in notes[sec].items():
            note_text_by_name[name.strip().lower()] = strip_desc_prefix(desc)

    all_new_names = (
        set(notes["new_minions"].keys())
        | set(notes["new_spells"].keys())
        | set(notes["new_minor_tw"].keys())
        | set(notes["new_major_tw"].keys())
    )
    all_changed_old_names = (
        notes["returning_minions_changed"]
        | notes["changed_minions"]
        | notes["returning_spells_changed"]
        | notes["returning_minor_tw_changed"]
        | notes["returning_major_tw_changed"]
        | {"Bananarama"}
    )

    # 1. Update existing 3,983 cards from Blizzard 37.2 API + Patch 37.2 Notes
    updated_count = 0
    for c in cards:
        b = blz_en.get(str(c["dbf"]))
        bz = blz_zh.get(str(c["dbf"]))
        if b:
            updated_count += 1
            bg = b.get("battlegrounds") or {}
            # Update numeric stats & armor & cost & tier
            if c["kind"] == "hero":
                if b.get("armor") is not None:
                    c["armor"] = int(b["armor"])
                if b.get("health") is not None:
                    c["hp"] = int(b["health"])
            elif c["kind"] == "minion":
                if b.get("attack") is not None:
                    c["atk"] = int(b["attack"])
                if b.get("health") is not None:
                    c["hp"] = int(b["health"])
                if bg.get("tier") is not None:
                    c["tier"] = int(bg["tier"])
                if b.get("cardTypeId") == 999 and b.get("manaCost") is not None:
                    c["cost"] = int(b["manaCost"])
                races = extract_races(b)
                if races:
                    c["races"] = races
                elif b.get("minionTypeId") is None and not (b.get("multiTypeIds") or []):
                    # Keep empty if minion genuinely lost its type; otherwise preserve
                    if c["name"] in all_changed_old_names:
                        c["races"] = []
            elif c["kind"] in ("tavern_spell", "spell", "hero_power"):
                if b.get("manaCost") is not None:
                    c["cost"] = int(b["manaCost"])
                if bg.get("tier") is not None:
                    c["tier"] = int(bg["tier"])

            # Update text if card changed in 37.2 and Blizzard API didn't strip template numbers
            new_en = clean_html(b.get("text", ""))
            new_zh = clean_html((bz or {}).get("text", ""))
            if c["name"] in all_changed_old_names:
                if new_en and not has_blank_template(new_en):
                    c["text"] = new_en
                elif c["dbf"] in EN_TEMPLATE_FIXES:
                    exp_name, fixed_text = EN_TEMPLATE_FIXES[c["dbf"]]
                    assert c["name"] == exp_name, f"dbf {c['dbf']} name mismatch: {c['name']} != {exp_name}"
                    c["text"] = fixed_text
                if new_zh and not has_blank_template(new_zh):
                    c["text_zh"] = new_zh
                elif c["dbf"] in ZH_TEMPLATE_FIXES:
                    c["text_zh"] = ZH_TEMPLATE_FIXES[c["dbf"]]
                # Refresh innate keywords for changed minions
                if c["kind"] == "minion":
                    kws = set(c["keywords"])
                    inferred = set(infer_keywords("minion", c["text"], b))
                    # Sync combat/mechanic keywords cleanly
                    for k in ("TAUNT", "DIVINE_SHIELD", "WINDFURY", "REBORN", "VENOMOUS", "POISONOUS", "STEALTH", "MAGNETIC", "RESILIENT", "BATTLECRY", "DEATHRATTLE", "BACON_RALLY", "AVENGE", "START_OF_COMBAT", "END_OF_TURN_TRIGGER", "MISSION"):
                        if k in inferred:
                            kws.add(k)
                        elif k in ("TAUNT", "BATTLECRY", "START_OF_COMBAT", "AVENGE", "END_OF_TURN_TRIGGER"):
                            kws.discard(k)
                    c["keywords"] = sorted(kws)

            # Update subsetTribes for Timewarp cards / spells if present
            tribes = extract_subset_tribes(b)
            if b.get("cardTypeId") == 999 and "tw_types" in c and tribes:
                c["tw_types"] = tribes

        # Pool membership updates for existing cards
        pools = set(c["pools"])
        name = c["name"]
        is_normal = not c.get("normal")

        if c["kind"] == "minion" and is_normal:
            if name in notes["removed_minions"] and "minion" in pools:
                pools.discard("minion")
            if name in (notes["returning_minions"] | notes["returning_minions_changed"]):
                # Only base tavern minion (exclude buddy/hero-power duplicates with same name)
                if b and not b.get("parentId") and b.get("cardTypeId") == 4:
                    pools.add("minion")
                    c["reachable"] = True
            # Dark Paradox variants (BG36_360t*) rotated out along with Dark Paradox
            if c["id"].startswith("BG36_360"):
                pools.discard("minion")

        if c["kind"] == "tavern_spell" and is_normal:
            if name in notes["removed_spells"] and "spell" in pools:
                pools.discard("spell")
            if name in (notes["returning_spells"] | notes["returning_spells_changed"]):
                if b and b.get("cardTypeId") == 42:
                    pools.add("spell")
                    c["reachable"] = True

        # Timewarp pool updates (Minor = tier 3, Major = tier 5)
        if is_normal and (b and b.get("cardTypeId") == 999 or "timewarp" in pools):
            if name in notes["removed_minor_tw"] and c["tier"] == 3:
                pools.discard("timewarp")
            if name in notes["removed_major_tw"] and c["tier"] == 5:
                pools.discard("timewarp")
            if name in (notes["returning_minor_tw"] | notes["returning_minor_tw_changed"]) and c["tier"] == 3:
                pools.add("timewarp")
                c["reachable"] = True
                c.setdefault("tw_types", extract_subset_tribes(b) if b else [])
                c.setdefault("tw_weight", 100)
            if name in (notes["returning_major_tw"] | notes["returning_major_tw_changed"]) and c["tier"] == 5:
                pools.add("timewarp")
                c["reachable"] = True
                c.setdefault("tw_types", extract_subset_tribes(b) if b else [])
                c.setdefault("tw_weight", 100)

        # Trinket pool updates (still used by Marin / Buttons / Power of Buttons)
        if c["kind"] == "trinket_lesser":
            if name in notes["removed_lesser_trinkets"]:
                pools.discard("trinket")
            if name in notes["returning_lesser_trinkets"]:
                pools.add("trinket")
                c["reachable"] = True
        if c["kind"] == "trinket_greater":
            if name in notes["removed_greater_trinkets"]:
                pools.discard("trinket")

        c["pools"] = sorted(pools)

    # Fix specific existing cards whose 37.2 text had stripped numbers on Blizzard API
    # Stone Age Slab (Activate (0)), Timewarped Bandit/Bloodbinder/Devourer (Activate (0)),
    # Efficient Engineer (Activate (1)), Timewarped Tipper (Activate (1)), Manasaber/Aberrant Tentacle.
    existing_text_patches = {
        "Efficient Engineer": (
            "Activate (1): Trigger another friendly minion's end of turn effects.",
            "Activate (1): Trigger another friendly minion's end of turn effects twice.",
        ),
        "Nether Drake": (
            "At the end of your turn, give your Dragons +2/+2 and improve this.",
            "At the end of your turn, give your Dragons +4/+4 and improve this.",
        ),
        "Stone Age Slab": (
            "Activate (0): Give the next minion you buy this turn +20/+20 and double its stats.",
            "Activate (0): Give the next minion you buy this turn +40/+40 and triple its stats.",
        ),
        "Timewarped Bandit": (
            "Activate (0): Discard a card for this to play 4 Blood Gems on all your minions.",
            "Activate (0): Discard a card for this to play 8 Blood Gems on all your minions.",
        ),
        "Timewarped Bloodbinder": (
            "Activate (0): Get 5 Blood Gems. They also count as Tavern spells.",
            "Activate (0): Get 10 Blood Gems. They also count as Tavern spells.",
        ),
        "Timewarped Devourer": (
            "Activate (0): Consume another friendly minion to gain its stats and 3 Gold.",
            "Activate (0): Consume another friendly minion to gain double its stats and 6 Gold.",
        ),
        "Timewarped Tipper": (
            "Activate (1): Increase your maximum Gold by 1.",
            "Activate (1): Increase your maximum Gold by 2.",
        ),
        "Timewarped Imp-filtrator": (
            "After you spend 7 Gold, give minions in the Tavern +3/+3 this game. (7 Gold left!)",
            "After you spend 7 Gold, give minions in the Tavern +6/+6 this game. (7 Gold left!)",
        ),
        "Lurking Leviathan": (
            "Whenever you summon a Beast, give it +2 Attack and improve this permanently.",
            "Whenever you summon a Beast, give it +4 Attack and improve this permanently.",
        ),
        "Echoing Roar": (
            "Give a friendly minion \"At the end of your turn, gain +3/+3.\"",
            "Give a friendly minion \"At the end of your turn, gain +3/+3.\"",
        ),
        "Sanctify": (
            "Give your minions with Divine Shield +4 Attack.",
            "Give your minions with Divine Shield +4 Attack.",
        ),
    }
    for c in cards:
        if c["name"] in existing_text_patches:
            norm_t, gold_t = existing_text_patches[c["name"]]
            c["text"] = gold_t if c.get("normal") else norm_t
            if c["name"] == "Efficient Engineer":
                c["keywords"] = [k for k in c["keywords"] if k != "BATTLECRY"]
        if c["name"] == "Echoing Roar":
            c["text_zh"] = "使一个友方随从获得“在你的回合结束时，获得+3/+3。”"
        elif c["name"] == "Sanctify":
            c["text_zh"] = "使你的圣盾随从获得+4攻击力。"
        elif c["name"] == "Lurking Leviathan":
            c["text_zh"] = (
                "每当你召唤野兽时，使其获得+4攻击力并永久提升此效果。"
                if c.get("normal")
                else "每当你召唤野兽时，使其获得+2攻击力并永久提升此效果。"
            )

    # Update Aberrant Tentacle token (BGFYM_002t) for 37.2: 1/1 without Taunt
    # (Zoatroid & Underrot Spawn & Underrot Infestor all produce 1/1 Tentacles in 37.2).
    if "BGFYM_002t" in by_id:
        t = by_id["BGFYM_002t"]
        t["atk"], t["hp"], t["keywords"], t["text"], t["text_zh"] = 1, 1, [], "", ""
    if "BGFYM_002t_G" in by_id:
        tg = by_id["BGFYM_002t_G"]
        tg["atk"], tg["hp"], tg["keywords"], tg["text"], tg["text_zh"] = 2, 2, [], "", ""

    # 2. Append brand-new 37.2 cards from Blizzard API (exact official dbf)
    new_dbfs_to_add: set[int] = set()
    # 2a. New heroes + hero powers
    for dbf in (136236, 136237, 136099, 136100):
        new_dbfs_to_add.add(dbf)

    # 2b. Collect all brand-new minions, spells, minor/major timewarp cards + golden + token children
    blz_by_name: dict[str, list[dict]] = {}
    for b in blz_en.values():
        blz_by_name.setdefault(b["name"].strip().lower(), []).append(b)

    def pick_base_blz(name: str, expected_types: tuple[int, ...], expected_tier: int | None = None) -> dict | None:
        cands = blz_by_name.get(name.strip().lower(), [])
        for b in cands:
            if b.get("cardTypeId") not in expected_types:
                continue
            if b.get("parentId"):
                continue
            bg = b.get("battlegrounds") or {}
            if expected_tier is not None and bg.get("tier") != expected_tier:
                continue
            return b
        return None

    new_card_roles: dict[int, str] = {}  # dbf -> role

    for name in sorted(set(notes["new_minions"].keys()) | {"Emerald Proto-Whelp"}):
        b = pick_base_blz(name, (4,))
        assert b is not None, f"Missing minion {name}"
        if b["id"] not in by_dbf:
            new_dbfs_to_add.add(b["id"])
            new_card_roles[b["id"]] = "minion"
            up = (b.get("battlegrounds") or {}).get("upgradeId")
            if up and str(up) in blz_en:
                new_dbfs_to_add.add(up)
                new_card_roles[up] = "minion_golden"
            for ch in b.get("childIds") or []:
                if ch != up and str(ch) in blz_en and ch not in by_dbf:
                    new_dbfs_to_add.add(ch)
                    new_card_roles.setdefault(ch, "token")

    for name in sorted(notes["new_spells"]):
        b = pick_base_blz(name, (42,))
        assert b is not None, f"Missing new tavern spell {name}"
        new_dbfs_to_add.add(b["id"])
        new_card_roles[b["id"]] = "spell"

    for name in sorted(notes["new_minor_tw"]):
        b = pick_base_blz(name, (999,), expected_tier=3)
        assert b is not None, f"Missing new Minor Timewarp {name}"
        new_dbfs_to_add.add(b["id"])
        new_card_roles[b["id"]] = "tw_minor"
        up = (b.get("battlegrounds") or {}).get("upgradeId")
        if up and str(up) in blz_en:
            new_dbfs_to_add.add(up)
            new_card_roles[up] = "tw_golden"

    for name in sorted(notes["new_major_tw"]):
        b = pick_base_blz(name, (999,), expected_tier=5)
        assert b is not None, f"Missing new Major Timewarp {name}"
        new_dbfs_to_add.add(b["id"])
        new_card_roles[b["id"]] = "tw_major"
        up = (b.get("battlegrounds") or {}).get("upgradeId")
        if up and str(up) in blz_en:
            new_dbfs_to_add.add(up)
            new_card_roles[up] = "tw_golden"

    def make_id(dbf: int) -> str:
        if dbf in by_dbf:
            return by_dbf[dbf]["id"]
        b = blz_en[str(dbf)]
        if b.get("cardTypeId") == 999 and "your second Hero Power." in clean_html(b.get("text", "")):
            return f"BG37_HeroPowerSpell_{dbf}"
        return f"BG37_DBF_{dbf}"

    added = 0
    for dbf in sorted(new_dbfs_to_add):
        if dbf in by_dbf:
            continue
        b = blz_en[str(dbf)]
        bz = blz_zh.get(str(dbf)) or {}
        bg = b.get("battlegrounds") or {}
        role = new_card_roles.get(dbf, "other")
        ct = b.get("cardTypeId")

        if ct == 3:
            kind = "hero"
        elif ct == 10:
            kind = "hero_power"
        elif ct == 42:
            kind = "tavern_spell"
        elif ct == 999:
            # Timewarp cards: minions have attack/health; spells & hero power spells do not
            kind = "minion" if (b.get("health") is not None) else "tavern_spell"
        else:
            kind = "minion"

        en_text = clean_html(b.get("text", ""))
        zh_text = clean_html(bz.get("text", ""))
        # Repair Blizzard API stripped numerals using official Patch 37.2 Notes / verified fixes
        if dbf in EN_TEMPLATE_FIXES:
            exp_name, fixed_text = EN_TEMPLATE_FIXES[dbf]
            assert b["name"] == exp_name, f"dbf {dbf} name mismatch: {b['name']} != {exp_name}"
            en_text = fixed_text
        elif has_blank_template(en_text) and not b.get("parentId"):
            nt = note_text_by_name.get(b["name"].strip().lower())
            if nt:
                en_text = nt
        if dbf in ZH_TEMPLATE_FIXES:
            zh_text = ZH_TEMPLATE_FIXES[dbf]

        up = bg.get("upgradeId")
        parent = b.get("parentId")
        golden_id = make_id(up) if (up and up in new_dbfs_to_add and str(up) in blz_en) else ""
        normal_id = make_id(parent) if (parent and role in ("minion_golden", "tw_golden")) else ""
        # Token golden links (e.g. U'cha's Monkey 136216 / 136217)
        if role == "token" and up and up in new_dbfs_to_add:
            golden_id = make_id(up)

        pools: list[str] = []
        if kind == "hero":
            pools = ["hero"]
        elif role == "minion":
            pools = ["minion"]
        elif role == "spell":
            pools = ["spell"]
        elif role in ("tw_minor", "tw_major"):
            pools = ["timewarp"]

        entry: dict = {
            "id": make_id(dbf),
            "dbf": dbf,
            "kind": kind,
            "name": b["name"],
            "name_zh": bz.get("name", b["name"]),
            "tier": int(bg.get("tier") or (1 if role == "token" else 0)),
            "atk": int(b.get("attack") or 0),
            "hp": int(b.get("health") or (30 if kind == "hero" else 0)),
            "armor": int(b.get("armor") or 0),
            "cost": int(b.get("manaCost") or 0),
            "races": extract_races(b),
            "assoc": extract_subset_tribes(b) if kind == "hero" else [],
            "keywords": infer_keywords(kind, en_text, b),
            "golden": golden_id,
            "normal": normal_id,
            "pools": pools,
            "text": en_text,
            "text_zh": zh_text,
            "pool_tag": 1 if role == "minion" else 0,
            "reachable": True,
        }
        if kind == "hero" and bg.get("heroPowerId"):
            entry["hero_power"] = make_id(bg["heroPowerId"])
        if role == "spell":
            tribes = extract_subset_tribes(b)
            if tribes:
                entry["lobby_req"] = tribes
        if role in ("tw_minor", "tw_major"):
            entry["tw_types"] = extract_subset_tribes(b)
            entry["tw_weight"] = 100
        # Attach race-based assoc for typeless minions tied to a tribe (if subsetTribes set)
        if role == "minion" and not entry["races"]:
            tribes = extract_subset_tribes(b)
            if tribes:
                entry["assoc"] = tribes

        cards.append(entry)
        by_dbf[dbf] = entry
        by_id[entry["id"]] = entry
        added += 1

    # 2c. Repair any Golden card blank template (`Activate ( )`, `spend Gold`) by copying the
    # exact cost/threshold number from its paired normal card (verified invariant in Battlegrounds).
    for c in cards[3983:]:
        if c["normal"] and has_blank_template(c["text"]):
            norm = by_id.get(c["normal"])
            if norm:
                m_act = re.search(r"Activate \((\d+)\)", norm["text"])
                if m_act and "Activate ( )" in c["text"]:
                    c["text"] = c["text"].replace("Activate ( )", f"Activate ({m_act.group(1)})")
                m_gold = re.search(r"spend (\d+) Gold", norm["text"])
                if m_gold and "spend Gold" in c["text"]:
                    c["text"] = c["text"].replace("spend Gold", f"spend {m_gold.group(1)} Gold")
                if m_act and "激活（ ）" in c["text_zh"]:
                    c["text_zh"] = c["text_zh"].replace("激活（ ）", f"激活（{m_act.group(1)}）")
                if m_gold and "花掉枚铸币" in c["text_zh"]:
                    c["text_zh"] = c["text_zh"].replace("花掉枚铸币", f"花掉{m_gold.group(1)}枚铸币")

    # 3. Append the two verified 37.2 cards absent from Blizzard's web API list:
    #    - N'Zoth (Deity, Tier 1 Aberration 1/1 Taunt, Deity (3))
    #    - Growing Ooze (Token, Tier 1 Aberration 2/1, discard buff + scaling)
    #    (Synthetic dbf 9937201/9937202 clearly marked as temporary pending hsdata 37.2 XML.)
    extra_verified = [
        {
            "id": "BGFYM_NZOTH",
            "dbf": 9937201,
            "kind": "minion",
            "name": "N'Zoth",
            "name_zh": "恩佐斯",
            "tier": 1,
            "atk": 1,
            "hp": 1,
            "armor": 0,
            "cost": 0,
            "races": ["ABERRATION"],
            "assoc": [],
            "keywords": ["TAUNT", "DEATHRATTLE"],
            "golden": "",
            "normal": "",
            "pools": [],
            "text": "Deity (3), Taunt. Deathrattle: Return to sleep. Reawakens after 3 friendly Aberrations die (except Deities).",
            "text_zh": "神明（3），嘲讽。亡语：重归沉睡。在3个友方畸变怪死亡后重新唤醒（神明除外）。",
            "pool_tag": 0,
            "reachable": True,
        },
        {
            "id": "BG37_OOZE",
            "dbf": 9937202,
            "kind": "minion",
            "name": "Growing Ooze",
            "name_zh": "生长软泥怪",
            "tier": 1,
            "atk": 2,
            "hp": 1,
            "armor": 0,
            "cost": 0,
            "races": ["ABERRATION"],
            "assoc": [],
            "keywords": [],
            "golden": "",
            "normal": "",
            "pools": [],
            "text": "If you discard this, give your minions and Deity +2/+1. Improve future Growing Oozes. (Can't be tripled.)",
            "text_zh": "如果你弃置这张牌，使你的随从和神明获得+2/+1，并提升此后的生长软泥怪。（无法三连。）",
            "pool_tag": 0,
            "reachable": True,
        },
    ]
    for e in extra_verified:
        cards.append(e)
        added += 1

    # --- Official hsdata 37.2.0.258741 (commit 79371753e3) canonical sync pass ---
    # Preserves all array indices 0..4283 (3,983 base + 301 added) and appends the 2 newly
    # verified golden cards (Scaled Sovereign Golden BG37_011_G, N'Zoth Golden BGFYM_009_G)
    # at indices 4284..4285.
    id_map_path = ROOT / "tools" / "data" / "hsdata_37_2" / "id_map_37_2.json"
    id_map: dict[str, str] = json.loads(id_map_path.read_text(encoding="utf-8"))
    for c in cards:
        for field in ("id", "golden", "normal", "hero_power", "spellcraft", "buddy"):
            val = c.get(field)
            if isinstance(val, str) and val in id_map:
                c[field] = id_map[val]
        if c["id"] == "BGFYM_009":
            c["dbf"] = 132510
            c["golden"] = "BGFYM_009_G"
        elif c["id"] == "BG36_305":
            c["dbf"] = 132156
            c["name_zh"] = "成长软泥怪"
        elif c["id"] == "BG37_011":
            c["golden"] = "BG37_011_G"

    # Append the 2 newly verified golden forms from live 37.2.0.258741 XML at the end (4284..4285)
    extra_goldens_37_2 = [
        {
            "id": "BG37_011_G",
            "dbf": 134534,
            "kind": "minion",
            "name": "Scaled Sovereign",
            "name_zh": "鳞甲龙君",
            "tier": 6,
            "atk": 10,
            "hp": 14,
            "armor": 0,
            "cost": 0,
            "races": ["DRAGON"],
            "assoc": [],
            "keywords": [],
            "golden": "",
            "normal": "BG37_011",
            "pools": [],
            "text": "Activate (2): Cast Dragonstorm twice. After you play a Dragon, refresh this.",
            "text_zh": "发动（2）：施放巨龙风暴，触发两次。在你使用一张龙牌后，复原此效果。",
            "pool_tag": 0,
            "reachable": True,
        },
        {
            "id": "BGFYM_009_G",
            "dbf": 135991,
            "kind": "minion",
            "name": "N'Zoth",
            "name_zh": "恩佐斯",
            "tier": 1,
            "atk": 2,
            "hp": 2,
            "armor": 0,
            "cost": 0,
            "races": ["ABERRATION"],
            "assoc": [],
            "keywords": ["TAUNT", "DEATHRATTLE"],
            "golden": "",
            "normal": "BGFYM_009",
            "pools": [],
            "text": "Deity (3), Taunt. Deathrattle: Return to sleep. Reawakens after 3 friendly Aberrations die (except Deities).",
            "text_zh": "神明（3）。嘲讽。亡语：再次沉睡。在3个友方畸变怪（神明除外）死亡后，再次唤醒。",
            "pool_tag": 0,
            "reachable": True,
        },
    ]
    for eg in extra_goldens_37_2:
        cards.append(eg)
        added += 1

    # Sync live 37.2.0.258741 client pool & text fixes verified from CardDefs.Bacon.xml:
    # 1. Remove 3 minions that do NOT carry IS_BACON_POOL_MINION=1 in live 37.2.0.258741
    retired_37_2_live = {"BG27_023", "BG34_171", "BG34_682"}
    for c in cards:
        if c["id"] in retired_37_2_live and "minion" in c["pools"]:
            c["pools"] = [p for p in c["pools"] if p != "minion"]
        # 2. Sanguine Champion live 37.2.0.258741 value is +1/+1 (+2/+2 golden)
        elif c["id"] == "BG23_017":
            c["text"] = "Battlecry and Deathrattle: Your Blood Gems give an extra +1/+1 this game."
            c["text_zh"] = "战吼，亡语：在本局对战中，你的鲜血宝石使随从额外获得+1/+1。"
        elif c["id"] == "BG23_017_G":
            c["text"] = "Battlecry and Deathrattle: Your Blood Gems give an extra +2/+2 this game."
            c["text_zh"] = "战吼，亡语：在本局对战中，你的鲜血宝石使随从额外获得+2/+2。"
        # 3. Restore missing digits in display text on 2 returning Timewarp cards
        elif c["id"] == "BG34_Giant_064":
            c["text"] = "Whenever a friendly minion gains Attack, give it +3 Health."
        elif c["id"] == "BG34_Giant_064_G":
            c["text"] = "Whenever a friendly minion gains Attack, give it +6 Health."
        elif c["id"] == "BG34_Giant_300":
            c["text"] = "After your hero takes damage, rewind it and give your Demons +2 Health."
        elif c["id"] == "BG34_Giant_300_G":
            c["text"] = "After your hero takes damage, rewind it and give your Demons +4 Health."

    # Update metadata
    base["meta"] = {
        "client_version": "37.2.0.258741",
        "server_patch": "37.2",
        "source": "37.0.2 base (3,983 cards) + HearthSim/hsdata 37.2.0.258741 (79371753e3) + Blizzard 37.2 API",
        "count": len(cards),
        "base_count": 3983,
        "added_37_2": added,
        "hsdata_commit": "79371753e3 (Patch 37.2.0.258741)",
    }

    # Sync "timewarp" pool membership onto every golden Timewarp card to match its normal form
    # (consistent with upstream AutoTavern schema and required by Timewarped Zerus golden checks).
    by_card_id = {c["id"]: c for c in cards}
    for c in cards:
        norm_id = c.get("normal")
        if norm_id and norm_id in by_card_id:
            norm_pools = by_card_id[norm_id]["pools"]
            pools = set(c["pools"])
            if "timewarp" in norm_pools:
                pools.add("timewarp")
            else:
                pools.discard("timewarp")
            c["pools"] = sorted(pools)

    # Write compact JSON lines matching TavernGym format
    with OUT_PATH.open("w", encoding="utf-8") as f:
        f.write('{"meta":' + json.dumps(base["meta"], ensure_ascii=False) + ',"cards":[\n')
        for idx, c in enumerate(cards):
            sep = "," if idx + 1 < len(cards) else ""
            f.write(json.dumps(c, ensure_ascii=False, separators=(",", ":")) + sep + "\n")
        f.write("]}\n")

    # Verification audit
    minion_pool = [c for c in cards if "minion" in c["pools"] and not c.get("normal")]
    spell_pool = [c for c in cards if "spell" in c["pools"] and not c.get("normal")]
    tw_minor = [c for c in cards if "timewarp" in c["pools"] and c["tier"] == 3 and not c.get("normal")]
    tw_major = [c for c in cards if "timewarp" in c["pools"] and c["tier"] == 5 and not c.get("normal")]
    heroes = [c for c in cards if "hero" in c["pools"]]
    trinkets = [c for c in cards if "trinket" in c["pools"]]
    blanks_en = [(c["id"], c["name"], c["text"]) for c in cards[3983:] if has_blank_template(c["text"])]
    print(f"Wrote {OUT_PATH}: total={len(cards)} (base=3983, added={added}, updated_existing={updated_count})")
    print(f"Pools: minions={len(minion_pool)}, spells={len(spell_pool)}, tw_minor={len(tw_minor)}, tw_major={len(tw_major)}, heroes={len(heroes)}, trinkets={len(trinkets)}")
    print(f"Remaining blank EN templates in new cards: {len(blanks_en)}")
    for item in blanks_en[:20]:
        print("  BLANK_EN:", item)


if __name__ == "__main__":
    build()
