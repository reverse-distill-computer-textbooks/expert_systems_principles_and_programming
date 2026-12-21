# Expert Systems: Principles and Programming

An independent study companion to Joseph C. Giarratano and Gary D. Riley, **third edition** (PWS Publishing, copyright 1998). The guide follows the authorized 2002 print reissue, ISBN 7-111-40844-2. It is a clearly labeled substitute for the requested 1989 first edition, whose complete section-level outline could not be verified. This is not the fourth edition; chapter boundaries differ.

Start with the [chapter index](CHAPTERS.md), or serve this directory with `python3 -m http.server 8000` and open `http://localhost:8000` for the searchable reader. The reader uses public CDN copies of Markdown/sanitizing/highlighting libraries; the Markdown and experiments work without them.

## How to study

1. Read chapters 1–3 to separate facts, knowledge, and inference.
2. Read chapters 4–6 to decide what uncertainty means, how it is tested, and when an expert system is the wrong choice.
3. Use chapters 7–12 to trace the distance between a rule that matches and a decision you can safely explain in a constrained operational workflow.
4. Run the [paired agenda lab](examples.md). Then find where the simple model stops matching CLIPS.

![Production rule feedback loop](diagrams/agenda.svg)

In a fictional parts-inspection workflow, discovering a surface blemish is an observation, while placing a hold is a policy decision. Keeping those distinct lets you explain why a rule fired without claiming the observation was sufficient evidence of a root cause.

See [edition evidence and citations](REFERENCES.md). These notes and lab are original, not an official CLIPS manual or a substitute for the source. Source material retains its original rights.
