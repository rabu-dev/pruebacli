# Web Project CLI Tool

This is a Rust-based command-line interface tool for creating web projects with various templates.

## Features

- Create web projects with a single command
- Multiple template options: React, Vue, Vanilla, Next.js, Svelte, Angular
- Simple and intuitive CLI interface
- Automatic project scaffolding

## Installation

First, make sure you have Rust installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then build the project:

```bash
cd pruebacli
cargo build --release
```

## Usage

### Create a new project

```bash
# Create a React project
cargo run -- create -n my-react-app

# Create a Vue project
cargo run -- create -n my-vue-app -t vue

# Create a Vanilla JS project
cargo run -- create -n my-vanilla-app -t vanilla

# Create a Next.js project
cargo run -- create -n my-next-app -t next

# Create a Svelte project
cargo run -- create -n my-svelte-app -t svelte

# Create an Angular project
cargo run -- create -n my-angular-app -t angular
```

### List available templates

```bash
cargo run -- templates
```

## Templates

- **React**: Creates a Create React App project with modern tooling
- **Vue**: Creates a Vue 3 project with TypeScript
- **Vanilla**: Creates a basic HTML/CSS/JS project with development tools
- **Next**: Creates a Next.js project with TypeScript and Tailwind
- **Svelte**: Creates a SvelteKit project with TypeScript
- **Angular**: Creates an Angular project with routing and strict mode

## Project Structure

The CLI tool is built with:

- `clap` for command-line argument parsing
- Standard library for file system operations and process execution
- Template-specific scaffolding functions

## How it Works

The tool creates project directories and runs the appropriate scaffolding commands for each template:

- React: Uses `create-react-app`
- Vue: Uses `npm create vue@latest`
- Vanilla: Creates basic HTML, CSS, JS files with a package.json
- Next: Uses `create-next-app`
- Svelte: Uses `sv create`
- Angular: Uses `@angular/cli`

## License

MIT