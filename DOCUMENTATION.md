# Web Project CLI Tool - Complete Solution

## Overview

This project provides two implementations of a CLI tool for creating web projects:

1. A Rust-based CLI tool with comprehensive features
2. A Bash script alternative that works immediately

Both implementations support creating web projects with various templates including React, Vue, Vanilla, Next.js, Svelte, and Angular.

## Rust Implementation

The Rust implementation is located in `/workspace/pruebacli/` and includes:

- A CLI interface using the `clap` crate
- Support for multiple web project templates
- Cross-platform compatibility
- Proper error handling

### Features

- **React**: Create React App with modern tooling
- **Vue**: Vue 3 project with TypeScript
- **Vanilla**: Basic HTML/CSS/JS with development tools
- **Next**: Next.js project with TypeScript and Tailwind
- **Svelte**: SvelteKit project with TypeScript
- **Angular**: Angular project with routing and strict mode

### Usage

```bash
# Build the project
cd /workspace/pruebacli
cargo build --release

# Create projects
cargo run -- create -n my-react-app -t react
cargo run -- create -n my-vue-app -t vue
cargo run -- create -n my-vanilla-app -t vanilla
cargo run -- create -n my-next-app -t next
cargo run -- create -n my-svelte-app -t svelte
cargo run -- create -n my-angular-app -t angular

# List templates
cargo run -- templates
```

## Bash Script Alternative

The bash script alternative is available at `/workspace/create-web-project.sh` and can be used immediately without Rust installation.

### Usage

```bash
# Make script executable
chmod +x /workspace/create-web-project.sh

# Create projects
/workspace/create-web-project.sh react my-react-app
/workspace/create-web-project.sh vue my-vue-app
/workspace/create-web-project.sh vanilla my-vanilla-app
/workspace/create-web-project.sh next my-next-app
/workspace/create-web-project.sh svelte my-svelte-app
/workspace/create-web-project.sh angular my-angular-app

# Show help
/workspace/create-web-project.sh help
```

## Project Structure

```
/workspace/
├── pruebacli/              # Rust implementation
│   ├── Cargo.toml          # Dependencies and project metadata
│   ├── src/
│   │   └── main.rs         # Main application code
│   └── README.md           # Documentation for Rust version
├── create-web-project.sh   # Bash script alternative
└── DOCUMENTATION.md        # This file
```

## How It Works

Both implementations follow the same core concept:

1. Parse command-line arguments (template type and project name)
2. Create a new directory for the project
3. Execute the appropriate scaffolding command or create template files
4. Provide feedback to the user

The Rust version provides more robust error handling and a better CLI experience, while the bash script provides immediate usability.

## Technologies Used

- **Rust**: For the main CLI implementation
- **Clap**: For command-line argument parsing
- **Node.js/npm**: For executing project scaffolding commands
- **Bash**: For the alternative implementation

## Installation Requirements

For the Rust version:
- Rust and Cargo (install with `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- Node.js and npm (usually already installed)

For the bash version:
- Bash shell
- Node.js and npm

## Extending the Tool

The tool can be extended with additional templates by:

1. Adding new template functions in the Rust code or bash script
2. Adding the template to the command-line argument parser
3. Updating the documentation

## Benefits

- **Fast project setup**: Create projects in seconds
- **Multiple templates**: Choose from popular frameworks
- **Consistent workflow**: Same command structure for all templates
- **Cross-platform**: Works on Windows, macOS, and Linux
- **Customizable**: Easy to extend with new templates

## License

MIT License - feel free to use and modify as needed.