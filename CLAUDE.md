# ServiceSync AI — Pipe (Screenpipe Plugin)

## What This Is
Local-first Screenpipe plugin that monitors dealership workstations via OCR and audio. Detects friction keywords and triggers the intelligence engine. "Flight recorder" for service advisor workstations.

## Stack
- Rust (Screenpipe SDK)
- SQLite local storage
- Webhooks to n8n on friction keyword triggers

## Current State
PRE-BUILD. All tasks unchecked. Critical priority.

## Key Concept
Privacy-first: only sends data to n8n when friction keywords are detected. Everything else stays local.

## Requirements
Screenpipe must be installed on target workstation.

## Don't
- Don't send all captured data upstream — only friction-triggered events
- Don't commit secrets
