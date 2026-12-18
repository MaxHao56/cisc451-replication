"""Minimal LLM client. The provider, model and temperature come from
config/pipeline.json; the API key from an environment variable.

Supported providers:
  "openai"     - any OpenAI-compatible /chat/completions endpoint
                 (set "base_url" for other compatible servers)
  "anthropic"  - Anthropic Messages API
  "replay"     - read recorded responses from a directory (used to rerun the
                 pipeline without API access from archived raw outputs)

Every request and response is archived under runs/<run>/llm/ so a run can be
replayed exactly.
"""
from __future__ import annotations

import hashlib
import json
import os
import urllib.request
from pathlib import Path


class LLM:
    def __init__(self, cfg: dict, archive: Path):
        self.cfg, self.archive = cfg, archive
        archive.mkdir(parents=True, exist_ok=True)

    def complete(self, prompt: str) -> str:
        key = hashlib.sha256(prompt.encode()).hexdigest()[:16]
        prov = self.cfg["provider"]
        if prov == "replay":
            path = Path(self.cfg["replay_dir"]) / f"{key}.json"
            return json.loads(path.read_text())["response"]
        if prov == "openai":
            text = self._openai(prompt)
        elif prov == "anthropic":
            text = self._anthropic(prompt)
        else:
            raise ValueError(f"unknown provider {prov}")
        (self.archive / f"{key}.json").write_text(json.dumps(
            {"model": self.cfg["model"], "temperature": self.cfg["temperature"],
             "prompt": prompt, "response": text}, indent=1))
        return text

    def _post(self, url: str, headers: dict, body: dict) -> dict:
        req = urllib.request.Request(url, json.dumps(body).encode(),
                                     {"content-type": "application/json", **headers})
        with urllib.request.urlopen(req, timeout=self.cfg.get("timeout_s", 300)) as r:
            return json.loads(r.read())

    def _openai(self, prompt: str) -> str:
        base = self.cfg.get("base_url", "https://api.openai.com/v1")
        key = os.environ[self.cfg.get("api_key_env", "OPENAI_API_KEY")]
        res = self._post(f"{base}/chat/completions", {"authorization": f"Bearer {key}"},
                         {"model": self.cfg["model"], "temperature": self.cfg["temperature"],
                          "messages": [{"role": "user", "content": prompt}]})
        return res["choices"][0]["message"]["content"]

    def _anthropic(self, prompt: str) -> str:
        key = os.environ[self.cfg.get("api_key_env", "ANTHROPIC_API_KEY")]
        res = self._post("https://api.anthropic.com/v1/messages",
                         {"x-api-key": key, "anthropic-version": "2023-06-01"},
                         {"model": self.cfg["model"], "temperature": self.cfg["temperature"],
                          "max_tokens": self.cfg.get("max_tokens", 8000),
                          "messages": [{"role": "user", "content": prompt}]})
        return "".join(b.get("text", "") for b in res["content"])
