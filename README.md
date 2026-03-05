# ServiceSync-Pipe

**Screenpipe plugin for dealership workstation monitoring**

Part of the ServiceSync Physical OS ecosystem - detects friction keywords and triggers the intelligence engine.

## Purpose

ServiceSync-Pipe is a local-first "Flight Recorder" that monitors dealership workstations for operational friction. It uses Screenpipe's OCR and audio capabilities to detect keywords like "Backorder", "CDK Error", or "Pending Authorization" and triggers the intelligence engine when friction is detected.

## Key Features

- **Local-First**: All processing happens on-device for privacy compliance
- **Trigger-Based**: Only sends data when friction keywords detected
- **Multi-Monitor**: Supports dealership multi-screen setups
- **Audio Detection**: Identifies customer sentiment and parts requests
- **Webhook Integration**: Sends friction events to n8n intelligence engine

## Architecture

```
Dealership Workstation
    ↓
Screenpipe (OCR + Audio)
    ↓
ServiceSync-Pipe Plugin
    ↓ (Friction Detected)
Webhook → n8n Intelligence Engine
```

## Friction Keywords

### Screen OCR Triggers
- "Backorder"
- "CDK Error"
- "Pending Authorization"
- "Wait"
- "Delayed"
- "Out of Stock"
- "System Error"

### Audio Triggers
- Customer frustration indicators
- Parts requests
- Technician questions
- Advisor escalations

## Tech Stack

- **Rust** - Screenpipe SDK
- **SQLite** - Local buffering
- **Webhooks** - n8n integration
- **Screen Capture API** - Context extraction

## Installation

```bash
# Install Screenpipe
curl -fsSL https://screenpipe.ai/install.sh | sh

# Clone this repo
git clone https://github.com/ServiceSync-AI/ServiceSync-Pipe.git
cd ServiceSync-Pipe

# Build the plugin
cargo build --release

# Configure webhook endpoint
cp .env.example .env
# Edit .env with your n8n webhook URL

# Run the plugin
cargo run --release
```

## Configuration

```env
# .env
N8N_WEBHOOK_URL=https://your-n8n-instance.com/webhook/friction-detector
FRICTION_KEYWORDS=Backorder,CDK Error,Pending Authorization,Wait,Delayed
AUDIO_DETECTION_ENABLED=true
SCREENSHOT_ON_TRIGGER=true
```

## Development Status

🔴 **CRITICAL PRIORITY** - Needed for NADA demo (18 days)

### Phase 1: MVP (This Week)
- [ ] Set up Rust development environment
- [ ] Install Screenpipe SDK
- [ ] Build basic keyword detection
- [ ] Implement webhook to n8n
- [ ] Test with sample screens

### Phase 2: Shreveport Test (Next Week)
- [ ] Deploy to Shreveport dealership
- [ ] Collect 48 hours of data
- [ ] Generate friction report
- [ ] Refine keyword detection

### Phase 3: NADA Demo (Week 3)
- [ ] Live demo on phone
- [ ] Show real-time friction detection
- [ ] Prove "Walking Tax" exists

## Related Repositories

- [ServiceSync-Intelligence-Engine](https://github.com/ServiceSync-AI/ServiceSync-Data-Pipeline) - Core data processing
- [ServiceSync-ShopSense](https://github.com/ServiceSync-AI/ServiceSync-ShopSense) - BLE beacon tracking
- [ServiceSync-Sidekick](https://github.com/ServiceSync-AI/ServiceSync-Sidekick) - Chrome extension
- [ServiceSync-Dashboard](https://github.com/ServiceSync-AI/ServiceSync-Dashboard) - Manager command center

## License

MIT

## Contact

Frazier Horn - frazier@servicesync.io
