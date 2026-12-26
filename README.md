# Linuxtor

<img width="1920" height="1080" alt="resim" src="https://github.com/user-attachments/assets/12a8d238-9dff-4165-af9d-aefc52694b1a" />


**A simple, accessible, and cross-distribution solution for easier Linux gaming setup.**

Linuxtor is a lightweight and practical application designed to simplify the installation of gaming packages across different Linux distributions.

The project aims to make gaming-related packages more accessible to Linux users and provide a unified interface for managing their installation.

Inspired by CachyOS's gaming package installation feature, Linuxtor brings a similar approach to a wider range of Linux distributions. Its goal is to make gaming setup options accessible beyond a single distribution and serve a broader Linux community.

The core idea is simple: automatically detect the Linux distribution, determine the appropriate installation method, and make installing gaming packages as straightforward as possible.

**Website:** [https://linuxtor.vercel.app](https://linuxtor.vercel.app)

---

## Table of Contents

- [Project Goals](#project-goals)
- [Why Linuxtor?](#why-linuxtor)
- [Features](#features)
- [How It Works](#how-it-works)
- [Package Infrastructure](#package-infrastructure)
- [Supported Distributions](#supported-distributions)
- [System Requirements](#system-requirements)
- [Technology](#technology)
- [Building from Source](#building-from-source)
- [Scope and Limitations](#scope-and-limitations)
- [Roadmap](#roadmap)
- [Contributing](#contributing)

## Project Goals

Linux gaming has evolved significantly over the years. Thanks to technologies and compatibility layers such as Steam, Proton, and Wine, gaming on Linux has become increasingly accessible.

However, preparing a Linux system for gaming can still involve several steps. Package names, dependencies, package managers, and installation methods vary between distributions.

These differences can make the setup process unnecessarily complicated, especially for users who are new to Linux.

Linuxtor aims to simplify this experience.

Instead of requiring users to search for separate installation guides and manually determine which packages are compatible with their distribution, Linuxtor provides a unified approach to gaming package installation.

The project focuses on building a simple, lightweight, and extensible infrastructure that works with the existing package management systems of supported Linux distributions.

## Why Linuxtor?

Linux distributions often provide their own tools and solutions for common system tasks. However, features available in one distribution are not always accessible to users of others.

Linuxtor was inspired by CachyOS's gaming package installation feature. The idea is to bring a similar level of convenience to users of other Linux distributions.

Rather than limiting these installation options to a single distribution, Linuxtor aims to make them available across a wider range of Linux systems.

The project's main priorities are:

- **Accessibility:** Making gaming package installation easier for Linux users.
- **Cross-distribution compatibility:** Supporting different Linux distributions through a unified application.
- **Simplicity:** Providing a straightforward experience without unnecessary complexity.
- **Practicality:** Focusing on tools and features that serve real-world needs.
- **Extensibility:** Maintaining an infrastructure that can accommodate additional distributions and packages.

Linuxtor is not intended to replace existing package managers or introduce a new package management system. Instead, it works with the existing infrastructure of each supported distribution to simplify package installation.

## Features

### Automatic Distribution Detection

Linuxtor automatically detects the Linux distribution it is running on.

Users do not need to manually select their distribution. The application identifies the system and determines the appropriate package installation method.

### Distribution-Specific Installation

Different Linux distributions use different package management systems and installation procedures.

Linuxtor handles these differences internally and uses the appropriate installation method for the detected distribution.

### Gaming Packages

The primary purpose of Linuxtor is to make packages commonly needed for Linux gaming accessible from a single interface.

Its package selection is inspired by the gaming packages available through CachyOS. The goal is to extend similar installation options to users of other Linux distributions.

### Simple User Experience

Linuxtor aims to keep the installation process straightforward and accessible.

Instead of searching for individual terminal commands or following separate installation guides for each package, users can manage the available installation options through a single application.

### Extensible Infrastructure

Linuxtor is designed with future expansion in mind.

Adding support for new distributions, expanding the available package selection, and improving existing installation methods are important parts of its development.

## How It Works

Linuxtor follows a straightforward installation workflow:

1. **Distribution Detection:** The application identifies the Linux distribution running on the system.
2. **Installation Method Selection:** The appropriate package management method is determined based on the detected distribution.
3. **Package Selection:** Users choose from the available gaming package options.
4. **Installation:** The selected packages are installed using the package infrastructure of the corresponding distribution.

This approach allows different distribution-specific installation methods to be managed through a single application rather than requiring separate tools for each distribution.

## Package Infrastructure

Linuxtor's gaming package selection is inspired by the gaming package installation feature of CachyOS.

The main idea is to make similar gaming package options available across multiple Linux distributions, rather than limiting them to CachyOS users.

Package installation is handled according to the package management system and installation procedures of each supported distribution.

## Supported Distributions

Linuxtor currently supports the following Linux distributions:

| Distribution | Status    |
| ------------ | --------- |
| Arch Linux   | Supported |
| Fedora       | Supported |
| Debian       | Supported |
| Ubuntu       | Supported |
| openSUSE     | Supported |
| Void Linux   | Supported |
| NixOS        | Supported |

Distribution support includes automatic system detection and the use of appropriate package installation methods.

Additional distributions may be supported in future releases.

## System Requirements

### Architecture

Currently supported architecture:

- x86_64 (AMD64)

ARM64 and other architectures are not supported at this time.

### Language

- Turkish

The current version of Linuxtor provides a Turkish-only interface. Additional language support is not yet available.

## Technology

Linuxtor is developed using the Rust programming language.

Rust was chosen to provide a lightweight, efficient, and maintainable application infrastructure.

The project aims to maintain a simple codebase while keeping distribution-specific installation methods manageable and extensible.

## Building from Source

Building Linuxtor from source requires Rust and Cargo.

### Requirements

- Rust
- Cargo
- A supported Linux distribution
- x86_64 architecture

### Clone the Repository

```bash
git clone https://github.com/USERNAME/Linuxtor.git
cd Linuxtor
```

### Build Release Version

```bash
cargo build --release
```

Once the build process is complete, the executable will be available in:

```text
target/release/
```

## Scope and Limitations

Linuxtor is currently under active development. It is important to distinguish between the features available in the current version and those planned for the future.

The current scope includes:

- Automatic Linux distribution detection.
- Distribution-specific package installation methods.
- Gaming package options inspired by CachyOS.
- x86_64 architecture support.
- Turkish language interface.

Linuxtor is not a general-purpose package manager, game launcher, or game store. Its primary focus is simplifying the installation of packages needed for gaming on Linux.

## Roadmap

The main development priority is improving the existing infrastructure and providing a consistent installation experience across supported distributions.

Planned areas of development include:

- [ ] Improving distribution detection.
- [ ] Expanding available gaming package options.
- [ ] Adding support for more Linux distributions.
- [ ] Improving installation procedures.
- [ ] Exploring support for additional processor architectures.
- [ ] Evaluating additional language support.
- [ ] Improving the overall user experience.

This roadmap may change as the project evolves and new requirements emerge.

## Contributing

Linuxtor aims to make Linux gaming setup more accessible to users across different distributions.

Contributions, suggestions, and bug reports are always welcome.

Areas where contributions can be particularly helpful include:

- Reporting distribution detection issues.
- Reporting package installation problems.
- Suggesting compatibility improvements for additional distributions.
- Recommending new gaming packages.
- Improving the interface and user experience.

If you encounter a bug or have a suggestion, feel free to open an issue on GitHub.

---

**Linuxtor — Making Linux gaming setup a little easier for everyone.**
