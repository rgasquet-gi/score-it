# SPDX-License-Identifier: Apache-2.0
"""End-to-end test of counting, game by game, on a phone-sized screen.

For every file in games/, the first example game is played through the real
interface: players are seated, each round is typed with the same widgets a
player would use (chips, steppers, toggles, keypad), then the totals shown on
screen and the winners of the results page are compared with the example's
expectation. A screenshot of each game is saved for the UX review.

Usage:
    python3 e2e/test_games.py --base http://127.0.0.1:3000 [--chrome /usr/bin/google-chrome] [--shots DIR]

Requires: pip install playwright pyyaml (and a Chromium/Chrome browser).
"""

import argparse
import glob
import os
import random
import re
import sys

import yaml
from playwright.sync_api import Page, sync_playwright

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def fmt(n: float) -> str:
    return f"{n:.0f}" if float(n).is_integer() else f"{n:.1f}".replace(".", ",")


def register(page: Page, base: str) -> None:
    n = random.randint(100000, 999999)
    page.goto(f"{base}/inscription")
    page.wait_for_load_state("networkidle")
    page.fill("input[name=email]", f"e2e{n}@example.org")
    page.fill("input[name=display_name]", f"Testeur{n}")
    page.fill("input[name=password]", "correct horse battery staple")
    page.check("input[name=accept_terms]")
    page.check("input[name=old_enough]")
    page.click("button[type=submit]")
    page.wait_for_url(f"{base}/", timeout=15000)


def seat_players(page: Page, base: str, game: dict, example: dict) -> None:
    page.goto(f"{base}/nouvelle-partie/{game['slug']}")
    page.wait_for_load_state("networkidle")
    page.wait_for_selector(".seat-row")
    # The organiser only keeps the score: remove their own seat.
    page.locator(".seat-row .icon-btn").first.click()
    for name in example["players"]:
        page.fill("#guest", name)
        page.locator("form.inline-form button").click()
    teams = example.get("teams") or []
    for i, team in enumerate(teams):
        page.select_option(f"#team-{i}", str(team))
    page.locator(".sticky-actions button").click()
    page.wait_for_url("**/partie/**", timeout=15000)
    page.wait_for_load_state("networkidle")
    page.wait_for_selector(".player-card")


def label_for(inp: dict, value, game: dict, players: list) -> str:
    kind = inp["type"]
    if kind == "player":
        return value
    if kind == "team":
        names = (game.get("teams") or {}).get("names") or []
        return names[int(value) - 1] if names else f"Équipe {value}"
    for opt in inp.get("options", []):
        if float(opt["value"]) == float(value):
            return opt["label"]
    raise AssertionError(f"{inp['key']}: no option {value}")


def set_value(scope, page: Page, inp: dict, value, field_id: str, game: dict, players: list) -> None:
    kind = inp["type"]
    if kind in ("int", "number"):
        box = page.locator(f"#{field_id}")
        box.fill(str(value))
        box.dispatch_event("change")
    elif kind == "bool":
        toggle = scope.locator(".toggle", has_text=inp["label"]).first
        on = toggle.get_attribute("aria-pressed") == "true"
        if bool(value) != on:
            toggle.click()
    else:
        text = label_for(inp, value, game, players)
        chips = scope.locator(".field-choice", has=page.locator("legend", has_text=inp["label"])).locator(".chip")
        chip = chips.filter(has_text=re.compile(rf"^\s*{re.escape(str(text))}\s*$")).first
        if chip.get_attribute("aria-pressed") != "true":
            chip.click()


def play_example(page: Page, base: str, game: dict, example: dict, shots: str) -> list:
    problems = []
    seat_players(page, base, game, example)
    players = example["players"]
    rounds = example["rounds"]
    for r, rnd in enumerate(rounds):
        for key, value in (rnd.get("round") or {}).items():
            inp = next(i for i in game.get("round_inputs", []) if i["key"] == key)
            set_value(page.locator(".round-card"), page, inp, value, f"r-{key}", game, players)
        for name, values in (rnd.get("players") or {}).items():
            seat = players.index(name)
            card = page.locator(".player-card").nth(seat)
            for key, value in values.items():
                inp = next(i for i in game.get("player_inputs", []) if i["key"] == key)
                set_value(card, page, inp, value, f"p{seat}-{key}", game, players)
        if r == 0:
            page.screenshot(path=os.path.join(shots, f"{game['slug']}.png"), full_page=True)
        warning = page.locator(".warning")
        if warning.count():
            problems.append(f"round {r + 1}: blocked with '{warning.first.inner_text()}'")
            return problems
        before = page.locator(".rounds summary").inner_text() if page.locator(".rounds summary").count() else ""
        page.locator(".sticky-actions .btn-ink").click()
        page.wait_for_function(
            "([b, single]) => { const s = document.querySelector('.rounds summary'); "
            "const err = document.querySelector('.error'); "
            "return err || single || (s && s.innerText !== b); }",
            arg=[before, game.get("rounds", {}).get("max") == 1],
            timeout=10000,
        )
        page.wait_for_timeout(300)
        if page.locator(".error").count():
            problems.append(f"round {r + 1}: {page.locator('.error').first.inner_text()}")
            return problems

    expect = example.get("expect", {})
    shown = {}
    for i, name in enumerate(players):
        text = page.locator(".player-card").nth(i).locator(".player-name small").inner_text()
        shown[name] = text.replace("Total", "").strip()
    for name, total in (expect.get("totals") or {}).items():
        if shown.get(name) != fmt(total):
            problems.append(f"{name}: shows {shown.get(name)!r}, expected {fmt(total)}")

    if "winners" in expect or "outcome" in expect:
        page.locator(".sticky-actions .btn-outline").click()
        page.wait_for_selector(".results", timeout=10000)
        headline = page.locator(".victory").inner_text()
        if game.get("mode") == "cooperative":
            won = "Victoire collective" in headline
            if "outcome" in expect and won != expect["outcome"]:
                problems.append(f"outcome shown {headline!r}, expected {expect['outcome']}")
        else:
            rows = page.locator(".results .rank-row")
            winners = sorted(
                rows.nth(i).locator(".grow").inner_text().split("\n")[0].strip()
                for i in range(rows.count())
                if rows.nth(i).locator(".rank").inner_text().strip() == "1"
            )
            expected = sorted(expect.get("winners") or [])
            # Nobody wins: everybody may still share rank 1 (e.g. all dead).
            if expected == [] and "Personne ne gagne" not in headline:
                problems.append(f"expected no winner, headline {headline!r}")
            elif expected and winners != expected:
                problems.append(f"winners shown {winners}, expected {expected}")
        page.screenshot(path=os.path.join(shots, f"{game['slug']}-results.png"), full_page=True)
    return problems


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", default="http://127.0.0.1:3000")
    ap.add_argument("--chrome", default=None)
    ap.add_argument("--shots", default=os.path.join(ROOT, "target", "e2e"))
    ap.add_argument("--only", default=None, help="slug of a single game")
    args = ap.parse_args()
    os.makedirs(args.shots, exist_ok=True)

    games = []
    for path in sorted(glob.glob(os.path.join(ROOT, "games", "*.yaml"))):
        with open(path, encoding="utf-8") as f:
            g = yaml.safe_load(f)
        if args.only and g["slug"] != args.only:
            continue
        games.append(g)

    failures = {}
    with sync_playwright() as p:
        launch = {"args": ["--no-sandbox"]}
        if args.chrome:
            launch["executable_path"] = args.chrome
        browser = p.chromium.launch(**launch)
        ctx = browser.new_context(
            viewport={"width": 390, "height": 844}, device_scale_factor=2,
            is_mobile=True, has_touch=True, locale="fr-FR",
        )
        page = ctx.new_page()
        console = []
        page.on("pageerror", lambda e: console.append(str(e)))
        page.on("console", lambda m: console.append(m.text) if m.type == "error" else None)
        register(page, args.base)
        for g in games:
            try:
                problems = play_example(page, args.base, g, g["examples"][0], args.shots)
            except Exception as e:  # noqa: BLE001 - report and continue
                problems = [f"{type(e).__name__}: {str(e).splitlines()[0]}"]
                page.screenshot(path=os.path.join(args.shots, f"{g['slug']}-error.png"), full_page=True)
            status = "ok" if not problems else "FAIL"
            print(f"{status:4} {g['slug']}" + ("" if not problems else "\n     " + "\n     ".join(problems)))
            if problems:
                failures[g["slug"]] = problems
        # Every screen must hydrate without a browser error.
        for path in ["/", "/jeux", "/classement", "/amis", "/profil", "/historique", "/recap/2026",
                     "/mentions-legales", "/confidentialite", "/cgu"]:
            page.goto(args.base + path)
            page.wait_for_load_state("networkidle")
            page.wait_for_timeout(300)
        if console:
            print("browser errors:", *console[:5], sep="\n  ")
            failures["browser"] = console
        browser.close()
    print(f"\n{len(games) - len([k for k in failures if k != 'browser'])}/{len(games)} games passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
