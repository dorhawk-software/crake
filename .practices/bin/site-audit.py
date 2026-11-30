#!/usr/bin/env python3
"""check-site's reading half: a site's facts are in the text it serves
(common/product-site.md).

    site-audit.py LIST      # LIST: a file with one path per line

Exit 0 clean, 1 findings, 2 a file it couldn't read.
"""
import json
import os
import re
import sys
from html.parser import HTMLParser

# The crawlers that find pages for search and for answers. Training ones
# (GPTBot, ClaudeBot, Google-Extended) are the owner's choice, so not here.
ANSWER_BOTS = ("Googlebot", "Bingbot", "OAI-SearchBot", "Claude-SearchBot", "PerplexityBot", "Applebot", "DuckAssistBot")
SIGNS = {"USD": r"US\$|\$|USD", "EUR": r"€|EUR", "GBP": r"£|GBP", "CZK": r"Kč|CZK", "MXN": r"MX\$|\$|MXN"}
INLINE = {"a", "abbr", "b", "bdi", "data", "em", "i", "mark", "s", "small", "span", "strong", "sub", "sup", "u"}
UNSEEN = {"script", "style", "template", "head"}


class Page(HTMLParser):
    """The served text (head, scripts, styles and templates left out) and the JSON-LD blocks."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.text, self.blocks, self.unseen, self.ld = [], [], [], False

    def handle_starttag(self, tag, attrs):
        if tag in UNSEEN:
            self.unseen.append(tag)
        if tag == "script" and (dict(attrs).get("type") or "").lower() == "application/ld+json":
            self.ld = True
            self.blocks.append((self.getpos()[0], []))
        if tag not in INLINE:
            self.text.append(" ")

    def handle_endtag(self, tag):
        if tag == "script":
            self.ld = False
        # The head may be left unclosed: the body ends it.
        if tag in UNSEEN and tag in self.unseen:
            del self.unseen[self.unseen.index(tag):]
        if tag not in INLINE:
            self.text.append(" ")

    def handle_data(self, data):
        if self.ld:
            self.blocks[-1][1].append(data)
        elif not self.unseen:
            self.text.append(data)


class OpenHead(Page):
    """A page whose head is never closed: its body tag closes it."""

    def handle_starttag(self, tag, attrs):
        if tag == "body" and "head" in self.unseen:
            self.unseen.remove("head")
        super().handle_starttag(tag, attrs)


def plain(text):
    """One space between words, none inside a number ("1 299" is "1299")."""
    text = re.sub(r"[\s   ]+", " ", text)
    return re.sub(r"(?<=\d) (?=\d{3}(?!\d))", "", text)


def says_price(text, price, currency):
    """The amount, with its currency beside it: a bare 49 is no price."""
    whole, _, cents = price.partition(".")
    amount = re.escape(whole)
    amount += r"(?:[.,]0{1,2})?" if not cents.strip("0") else r"[.,]" + re.escape(cents.ljust(2, "0"))
    if len(whole) > 3:
        amount = re.escape(whole[:-3]) + "[,.]?" + re.escape(whole[-3:]) + amount[len(re.escape(whole)):]
    sign = SIGNS.get(currency, re.escape(currency))
    number = rf"(?<![\d.,]){amount}(?!\d|[.,]\d)"
    return re.search(rf"(?:{sign})\s?{number}|{number}\s?(?:{sign})", text) is not None


def nodes(value):
    if isinstance(value, list):
        for item in value:
            yield from nodes(item)
    if isinstance(value, dict):
        yield value
        for item in value.values():
            yield from nodes(item)


def facts(data):
    """The prices (amount, currency) and system versions a JSON-LD block claims."""
    prices, systems = [], []
    for node in nodes(data):
        currency = node.get("priceCurrency")
        for key in ("price", "lowPrice", "highPrice"):
            amount = str(node.get(key, "")).strip()
            # Free has too many words to look for: a reviewer reads it.
            if currency and re.fullmatch(r"\d+(\.\d+)?", amount) and float(amount) > 0:
                prices.append((amount, currency))
        for name, version in re.findall(r"([A-Za-z]+) (\d+(?:\.\d+)*)", str(node.get("operatingSystem", ""))):
            systems.append(f"{name} {version}")
    return list(dict.fromkeys(prices)), list(dict.fromkeys(systems))


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except (OSError, UnicodeDecodeError) as e:
        print(f"check-site: can't read {path}: {e}", file=sys.stderr)
        sys.exit(2)


def allowed(raw, fact):
    """A mark that names the fact, with a reason of three words or more."""
    marks = re.findall(rf"practices-allow site {re.escape(fact)}:([^\n]*?)(?:-->|$)", raw, re.M)
    return any(len(reason.split()) >= 3 for reason in marks)


def blocks_of(path, raw):
    """The page's served text, its JSON-LD facts by line, and what doesn't parse."""
    page = OpenHead()
    page.feed(raw)
    page.close()
    found, broken = [], []
    for line, parts in page.blocks:
        try:
            found.append((line, *facts(json.loads("".join(parts)))))
        except ValueError as e:
            broken.append(f"{path}:{line} the JSON-LD doesn't parse ({e}), so nobody reads it. Fix: make it valid JSON.")
    return plain("".join(page.text)), found, broken


def check_page(path):
    raw = read(path)
    text, found, findings = blocks_of(path, raw)
    for line, prices, systems in found:
        for amount, currency in prices:
            if not says_price(text, amount, currency) and not allowed(raw, amount):
                findings.append(f"{path}:{line} the JSON-LD says {amount} {currency}, and the page's served text doesn't."
                                " Fix: write the price with its currency in the HTML, not only in an attribute or a script.")
        for system in systems:
            if system not in text and not allowed(raw, system):
                findings.append(f"{path}:{line} the JSON-LD says {system}, and the page's served text doesn't."
                                " Fix: write what it runs on in the HTML.")
    return findings


def check_llms(path):
    """Every price of the page beside it: an answer is made from either file."""
    beside = os.path.join(os.path.dirname(path), "index.html")
    if not os.path.isfile(beside):
        return []
    raw, text = read(beside), plain(read(path))
    prices = [p for _, found, _ in blocks_of(beside, raw)[1] for p in found]
    return [f"{path}:1 {beside} says {amount} {currency}, and this file doesn't. Fix: write the same price here."
            for amount, currency in dict.fromkeys(prices)
            if not says_price(text, amount, currency) and not allowed(raw, amount)]


def groups(raw):
    """robots.txt's groups: the agents, and each rule with its line and whether it's marked."""
    out, agents, rules = [], [], []
    above = ""
    for number, line in enumerate(raw.splitlines(), 1):
        key, _, value = (part.strip() for part in line.split("#")[0].partition(":"))
        if key.lower() == "user-agent":
            if rules:
                out.append((agents, rules))
                agents, rules = [], []
            agents.append(value.lower())
        elif key.lower() in ("allow", "disallow"):
            mark = re.search(r"practices-allow site:(.*)", line) or re.search(r"practices-allow site:(.*)", above)
            rules.append((key.lower(), value, number, bool(mark) and len(mark.group(1).split()) >= 3))
        above = line
    return out + ([(agents, rules)] if agents else [])


def check_robots(path):
    parsed, findings = groups(read(path)), []
    for bot in ANSWER_BOTS:
        named = [rules for agents, rules in parsed if bot.lower() in agents]
        mine = [rule for rules in named or [r for a, r in parsed if "*" in a] for rule in rules]
        if any(key == "allow" and value in ("/", "/*") for key, value, _, _ in mine):
            continue
        for key, value, number, marked in mine:
            if key == "disallow" and value in ("/", "/*") and not marked:
                findings.append(f"{path}:{number} shuts out {bot}, so the site isn't in its search or answers."
                                " Fix: allow it, or mark the line with its reason.")
    return findings


def main(listing):
    findings, files = [], read(listing).splitlines()
    # llms.txt repeats the page beside it, so either one's change reads both.
    beside = [os.path.join(os.path.dirname(f), "llms.txt") for f in files if os.path.basename(f) == "index.html"]
    for path in dict.fromkeys(files + [f for f in beside if os.path.isfile(f)]):
        check = {"robots.txt": check_robots, "llms.txt": check_llms}.get(os.path.basename(path), check_page)
        findings += check(path)
    if not findings:
        return 0
    print("The site's facts aren't in the text it serves (common/product-site.md):")
    for finding in findings:
        print(f"  - [site] {finding}")
    print(f"{len(findings)} finding{'' if len(findings) == 1 else 's'}. A deliberate exception names its fact:"
          ' "practices-allow site 14.99: reason" (robots.txt: "practices-allow site: reason").')
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
