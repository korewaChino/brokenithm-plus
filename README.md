# Brokenithm+

Brokenithm+ is an "addon" to the original Brokenithm project, a virtual CHUNITHM controller on tablet devices.

This repository contains Fritzing diagrams and a Linux GPIO driver for the mainstream Raspberry Pi series to connect to Backflow's ChuniIO frontend.

## Overview

While you don’t need a full Raspberry Pi just to poll GPIO pins and send WebSocket messages, it’s a great starting point if you:

- Want to quickly prototype
- Need an easy, Linux-native GPIO interface
- Plan to expand into a larger Backflow-based setup

This repository demonstrates how to map arbitrary GPIO inputs into the Backflow message queue, which can then be routed to any supported virtual device.

If you're building a custom Backflow-compatible virtual device from scratch, it is recommended you do not use this as-is, rather use it as a reference for how the Backflow WebSockets IPC works.

### How Backflow Fits In

Backflow uses a simple message queue over WebSocket or Unix Domain Sockets (UDS).
Any process can post events to this queue — no need to rebuild Backflow itself.
This repository is a demonstration of how to poll and route arbitrary GPIO inputs into the Backflow message queue.

> This project is not affiliated with Sega, Konami, or CHUNITHM in any way.
> It is provided purely for educational purposes.

## Getting Started

### Prerequisites

- A Raspberry Pi 3 or later
- A Linux distribution with kernel GPIO support (e.g., Raspberry Pi OS, Ubuntu, Fedora, etc.)
- Rust toolchain installed (use `rustup` for easy management)
- `cross` for cross-compilation if building on a non-Raspberry Pi system

### Building

This project has Justfile scripts for cross-compiling to AArch64, which can be used to build the project for Raspberry Pi devices. You may also build it directly on the Raspberry Pi itself, if you wish to wait.

To build the project, run:

```bash
just build-release
```

This will compile the project in release mode, optimizing for performance.

You may also directly push the code to your Raspberry Pi and run it there:

```bash
just deploy-release
```

This will copy the compiled binary to `/tmp/brokenithm-plus` on your Raspberry Pi, assuming you have SSH access set up.

Create an .env file in the root directory of the project with the following content:

```env
DEST_IP=<your_raspberry_pi_ip>
DEPLOY_USER=<your_username>
```
