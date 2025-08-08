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
