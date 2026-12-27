# Linuxtor

<img width="1920" height="1080" alt="resim" src="https://github.com/user-attachments/assets/94ffa5bc-5f25-43aa-8346-7747c6e957c3" />

**A lightweight Linux desktop application for discovering, selecting, and installing gaming packages across multiple Linux distributions.**

Linuxtor is an open-source desktop application designed to make installing essential gaming software easier and more accessible across different Linux distributions.

Inspired by CachyOS's gaming package installation feature, Linuxtor brings a similar approach to a wider range of Linux users. Instead of manually searching for packages, figuring out distribution-specific commands, and handling installation procedures individually, users can manage their preferred gaming packages through a single graphical interface.

Built with Rust and powered by egui, Linuxtor focuses on simplicity, performance, and distribution compatibility while keeping the installation process transparent and easy to follow.

With support for both x86_64 and ARM64 architectures, Linuxtor aims to bring a consistent gaming installation experience to a broader range of Linux hardware.

---

## Overview

Linux gaming has become increasingly accessible thanks to technologies such as Steam, Proton, Wine, Vulkan, and Flatpak. However, setting up a gaming environment can still involve different installation procedures depending on the distribution being used.

Package names, package managers, repositories, and installation commands vary between distributions. This can make the initial setup unnecessarily complicated, especially for users who are new to Linux.

Linuxtor aims to simplify this process by providing a unified graphical interface that detects the current Linux distribution and selects the appropriate installation method.

The goal is straightforward: make gaming-related software installation easier without requiring users to remember distribution-specific terminal commands.

## Features

### Automatic Distribution Detection

Linuxtor automatically identifies the Linux distribution running on the system and determines the appropriate package installation method.

Installation procedures are adapted to the detected distribution and its package management infrastructure.

### Package Selection

Users can browse available installation options and choose which packages they want to install.

- Install individual packages.
- Select multiple packages for batch installation.
- Review selected packages before proceeding.
- Avoid unnecessary installations by choosing only the components you need.

### Flatpak Integration

Linuxtor provides optional Flatpak installation support for selected gaming applications.

Currently supported applications include:

- Heroic Games Launcher
- Faugus Launcher

This allows users to install these applications through Flatpak without having to manage their installation separately.

### Installation Preview

Before starting an installation, Linuxtor displays the selected packages and the commands that will be executed.

This provides users with an opportunity to review the planned operations before making changes to their system.

### Live Installation Logs

Installation output is displayed directly within the application.

Users can follow the installation process, monitor terminal output, and identify potential errors without switching between multiple windows.

### NixOS Support

NixOS uses a declarative configuration model that differs from traditional package management systems.

Linuxtor handles this through a dedicated configuration approach:

- Creates a separate configuration file for gaming packages.
- Backs up the existing configuration before making changes.
- Keeps gaming-related configuration separate from the main system configuration.

NixOS installation involves changes to system configuration files and should be reviewed carefully.

### Frequently Asked Questions

The integrated FAQ section provides useful information about the application, its installation procedures, and how Linuxtor operates.

---

## Supported Distributions

Linuxtor aims to support multiple Linux distributions through distribution-specific installation methods.

| Distribution | Support |
|---|---|
| Arch Linux and Arch-based distributions | Supported |
| CachyOS | Supported |
| Fedora | Supported |
| Debian | Supported |
| Ubuntu | Supported |
| Void Linux | Supported |
| openSUSE Tumbleweed | Supported |
| NixOS | Supported |

Package availability and installation procedures may differ depending on the distribution, enabled repositories, and system configuration.

## Supported Architectures

Linuxtor supports the following architectures:

- **x86_64 (AMD64)**
- **AArch64 (ARM64)**

This allows the application to run on both traditional desktop hardware and compatible ARM-based Linux systems.

---

## Language Support

Linuxtor currently provides a multilingual graphical interface.

Available languages:

- English
- German (Deutsch)
- Turkish (Türkçe)

The application is designed to make its installation features accessible to users from different language backgrounds.

---

## Technology Stack

Linuxtor is built using Rust and the egui graphical user interface framework.

| Component | Technology |
|---|---|
| Programming Language | Rust |
| GUI Framework | egui |
| Application Framework | eframe |
| Supported Architectures | x86_64 (AMD64), AArch64 (ARM64) |
| Application Type | Desktop GUI |

Rust provides a lightweight and efficient foundation, while egui offers a responsive graphical interface without requiring a heavyweight desktop application framework.

---

## Building from Source

### Requirements

To build Linuxtor from source, you will need:

- Rust 1.89 or later
- Cargo
- A supported Linux environment
- Required system development dependencies for the GUI backend

### Clone the Repository

```bash
git clone https://github.com/Cosmayy/linuxtor-hello.git
cd linuxtor-hello
```

### Build

Compile the application in release mode:

```bash
cargo build --release
```

### Run

After a successful build:

```bash
cargo run --release
```

Alternatively, execute the compiled binary:

```bash
./target/release/linuxtor
```

---

## Installation and Permissions

Linuxtor requires administrator privileges for operations that modify system packages or configuration files.

Depending on the detected distribution, the application uses the appropriate package management tools to perform installation operations.

Users should review the installation preview before proceeding, particularly when using NixOS or systems with customized package configurations.

---

## Known Limitations

Linuxtor is currently under active development. While the application provides its core functionality, there are still limitations to consider.

- **Immutable Distributions:** Systems such as SteamOS, Bazzite, and Fedora Silverblue are not currently supported.
- **Package Availability:** Package names, repositories, and installation procedures may vary between distributions.
- **NixOS Configuration:** Gaming package installation involves modifying system configuration files.
- **Administrator Privileges:** System-level installation operations require elevated permissions.

Some functionality may behave differently depending on the distribution, package manager, repository configuration, and system environment.

---

## Project Goals

Linuxtor is developed with the idea that setting up a Linux gaming environment should not require extensive distribution-specific knowledge.

The project aims to:

- Simplify gaming software installation across Linux distributions.
- Provide a consistent graphical experience regardless of the package manager.
- Reduce the need for manually entering installation commands.
- Make gaming-related applications easier to discover and install.
- Keep the application lightweight and efficient.
- Expand compatibility with additional Linux distributions and hardware architectures.
- Improve accessibility through multilingual interface support.

Linuxtor is intended to complement existing Linux package management systems, not replace them.

---

## Feedback and Contributions

Linuxtor is an evolving project, and feedback from the Linux community plays an important role in its development.

If you encounter a bug, experience a compatibility issue, or have an idea for improving the application, feel free to open an issue on GitHub.

When reporting a problem, including the following information can help:

- Linux distribution and version.
- System architecture (x86_64 or ARM64).
- Package manager and system configuration, if relevant.
- Steps to reproduce the issue.
- Relevant installation logs or error messages.

**GitHub Issues:**  
https://github.com/Cosmayy/linuxtor-hello/issues

Contributions, suggestions, and constructive feedback are welcome.

---

## Project Links

- **GitHub Repository:** https://github.com/Cosmayy/linuxtor-hello
- **Website:** https://linuxtor.vercel.app

---

*Linuxtor — Making Linux gaming installations a little easier for everyone.*
