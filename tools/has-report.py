#!/usr/bin/env python3
"""Exit 0 when the text on stdin ends with a worker report, else 1.

Same rule as final_json() in run-cycle.py: the last JSON object in the text has a
"status" key and nothing follows it except a closing code fence.
"""
import json
import sys

text = sys.stdin.read().rstrip()
if text.endswith("```"):
    text = text[:-3].rstrip()
for i in range(len(text) - 1, -1, -1):
    if text[i] == "{":
        try:
            parsed = json.loads(text[i:])
            if isinstance(parsed, dict) and "status" in parsed:
                sys.exit(0)
        except json.JSONDecodeError:
            continue
sys.exit(1)
