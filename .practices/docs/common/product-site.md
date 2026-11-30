# A product's website states its facts

For a project that has a product site, or a product page. People ask an
assistant or a search engine what to buy. Those read what the site
serves, and answer from the facts they find there.

What is known about it, and what isn't (read 2026-11-28):
- Google says its AI features need no special files, markup or Markdown.
  Text in textual form, and structured data that matches it, are its
  ordinary advice
  ([AI features](https://developers.google.com/search/docs/appearance/ai-features),
  [its guide](https://developers.google.com/search/docs/fundamentals/ai-optimization-guide)).
- OpenAI says a site that opts out of OAI-SearchBot isn't shown in
  ChatGPT's search answers
  ([its bots](https://developers.openai.com/api/docs/bots)).
- A host's study of its own traffic found that OpenAI's, Anthropic's and
  Perplexity's crawlers ran no scripts. Google's and Apple's did. It is
  from December 2024, so it may have changed
  ([the study](https://vercel.com/blog/the-rise-of-the-ai-crawler)).
- "Clear facts beat a known brand" isn't shown. The vendors who say so
  sell the cure. One preprint, by such a vendor, found global brands in
  73 % of the relevant answers and niche ones in 11 %
  ([the preprint](https://arxiv.org/abs/2606.20065)).

So these rules promise no ranking. They keep a site from hiding its own
facts, which costs readers without scripts just as much.

## The facts are in the served page's text

**What.** What it costs, what it runs on and what it does are words in
the HTML the server sends. Not in an attribute, a script, a picture or
only the structured data. Structured data says what the page says.

**Why.** An iPhone app's home page drew its prices as flap digits, with a
script, from an attribute (`data-flaps="14.99"`). Its served text read
"Yearly, just $1.25 a month, $ /yr". The four prices stood only in the
JSON-LD, in three languages. Everyone who checked the page saw them,
because a browser runs the script. Drawn so since 2026-11-01, found on
2026-11-28, the day this rule was written; the app's repository is private, so there's no commit
to link.

**Apply.**
1. Write the value as the element's text, and let the script replace it:
   `<span data-flaps="14.99">14.99</span>`.
2. Read the page as it is served (`curl`, scripts off). Can a stranger
   say what it is, what it costs and what it runs on?
3. A page built by a script renders on the server, or at build time.

**Check.** `check-site` reads each `.html` page with JSON-LD. A price
(`price`, `lowPrice`, `highPrice`, with its currency beside it) or a
system version (`operatingSystem`) that the served text doesn't say is a
finding. So is JSON-LD that doesn't parse. It runs in lint (so CI), in
claude-hook after edits and before the turn ends, and in pre-commit. A
price of 0 isn't read: "free" has too many words. A page without JSON-LD
and a site built outside git aren't read yet
([ROADMAP.md](../ROADMAP.md)).

An exception names its fact, anywhere on the page:
`<!-- practices-allow site 14.99: shown once the region is chosen -->`.

## One fact reads the same everywhere

**What.** A price, a date, a requirement or a status reads the same on
every page, in the structured data, in `llms.txt` if there is one, and in
the store. `llms.txt` is optional: Google doesn't use it.

**Why.** An answer is made from whichever copy was read. A launch changes
a status ("coming soon") on every page at once. On the same site 31
pages in each of three languages name the launch date (2026-11-28).

**Apply.** Generate the copies from one place. List the pages a launch,
a price or a date change touches before the day.

**Check.** `check-site` compares the prices: those of an `index.html`'s
JSON-LD with the page's text and with the `llms.txt` beside it. Dates,
statuses and the store's own text are the reviewer's.

## The answer crawlers aren't shut out

**What.** `robots.txt` lets the search and answer crawlers read a public
product site: Googlebot, Bingbot, OAI-SearchBot, Claude-SearchBot,
PerplexityBot, Applebot and DuckAssistBot. The training crawlers (GPTBot,
ClaudeBot, Google-Extended) are a separate choice, the owner's.

**Why.** A site that shuts out OAI-SearchBot isn't in ChatGPT's search
answers, and nothing on the site shows it. Blocking "AI bots" in one
stroke blocks both kinds. No project here has paid for this one yet.

**Apply.** Name the crawlers, so a stricter default can't shut them out.
Check the host's own bot settings too: they can refuse a crawler that
`robots.txt` allows.

**Check.** `check-site` reads each `robots.txt`: a `Disallow: /` that one
of these crawlers obeys is a finding. A site that isn't public marks the
line: `# practices-allow site: a private beta, not public yet`. The
host's settings and a partial `Disallow` are the reviewer's.

## It says who it's for, and who it isn't for

**What.** The first screen says what the product is. The page names who
it is for, who it isn't for, how it differs from what people use now,
and its limits. Plain sentences, each with a fact in it.

**Why.** "The best way to focus" matches no question anyone asks. "For
people who keep tapping Ignore Limit; iPhone only" does. A reader who
it isn't for also leaves before buying, not after.

**Apply.** For each claim, ask which fact carries it: a number, a limit,
a named alternative. Compare with other products fairly and with a date:
it's a fact about someone else's work. Never add a claim, a rating or a
review for a crawler's sake.

**Check.** Judgement: a reviewer reads the page as a stranger who asks
"is this for me?".
