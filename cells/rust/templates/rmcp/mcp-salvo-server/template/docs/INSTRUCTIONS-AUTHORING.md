# Authoring the server instructions (`src/instructions.md`)

The instructions string is what every client session reads
before it sees a tool. It is authored as its own file —
`src/instructions.md` in the server crate — embedded at
compile time with `include_str!`, and set in `get_info`.
No inline literal in the handler, no runtime file read: a
diff of the file is a diff of what every client reads.

## The limits (client behaviour, not style)

- **Total ≤ 2,048 chars.** A major client truncates server
  instructions at 2,048 characters; anything past the
  ceiling is client-dependent — treat it as unsaid.
- **First line ≤ 250 chars, and self-sufficient.** A
  deferred server may be shown to the model as its first
  line alone, truncated to 250 chars. A model that sees
  nothing else must still behave correctly.
- Count in **chars**, not bytes.

The three limits tests at the bottom of `src/server.rs`
hold these numbers mechanically, plus the rule that the
string names only tools that exist. A wired string without
its tests is not done.

## The shape

1. **Line 1 is the contract.** The single most important
   rule, its tool, and its skip rule, in one line: "Call
   `dashboard_data` before … — skip it when …". If the
   server has a safety rule, the safety rule is line 1.
   Every call rule pairs with a skip rule in the same
   breath — over-calling is the failure the field exists
   to prevent.
2. **Plain prose for purpose, short imperatives for
   rules.** One short paragraph may say what the server is
   and what its tools return; then one imperative per line.
   No headings, no tables, no nested lists — they spend
   the budget on structure the model does not need and
   break under first-line truncation.
3. **Encode what schemas cannot.** Cross-tool ordering and
   selection, non-obvious semantics a parameter does not
   express, environment facts the model cannot discover
   from the tool list, and failure behaviour: when to stop,
   when not to retry, what to disclose. A refusal is named
   as a gate working, not an error to route around.
4. **Describe the installed server, not the roadmap.**
   Tool names, surfaces, and behaviours are stated as the
   live build serves them. When a landed change alters
   what the string describes, the string is re-drafted in
   the same act.

## Anti-patterns (all observed in the fleet)

- The one-line string of 600–2,000 chars: the 250-char
  window cuts mid-sentence, and the rule past the cut is
  the one that mattered.
- Over the ceiling: everything past 2,048 is a coin flip
  per client.
- Description instead of rules: a string that only says
  what the server *is* spends the field without steering
  behaviour — no call rule, no skip rule, no failure
  behaviour.
- README voice: the model is the only reader. Write for it.
