use clap::Parser;
use std::fs;
use std::process::Command;
use std::path::Path;

#[derive(Parser)]
#[command(name = "web-project-cli")]
#[command(about = "A CLI tool for creating web projects")]
enum Cli {
    /// Create a new web project
    Create {
        /// Project name
        #[arg(short, long)]
        name: String,
        
        /// Project type (react, vue, vanilla, next)
        #[arg(short, long, default_value = "react")]
        template: String,
    },
    
    /// List available templates
    Templates,
}

fn main() {
    let cli = Cli::parse();
    
    match cli {
        Cli::Create { name, template } => {
            println!("Creating {} project: {}", template, name);
            
            // Create project directory
            fs::create_dir_all(&name).expect("Failed to create project directory");
            
            match template.as_str() {
                "react" => create_react_project(&name),
                "vue" => create_vue_project(&name),
                "vanilla" => create_vanilla_project(&name),
                "next" => create_next_project(&name),
                "svelte" => create_svelte_project(&name),
                "angular" => create_angular_project(&name),
                _ => {
                    eprintln!("Unknown template: {}", template);
                    println!("Available templates: react, vue, vanilla, next, svelte, angular");
                }
            }
        }
        Cli::Templates => {
            println!("Available templates:");
            println!("- react: Create React App with modern tooling");
            println!("- vue: Vue 3 project with TypeScript");
            println!("- vanilla: Basic HTML/CSS/JS with development tools");
            println!("- next: Next.js project with TypeScript and Tailwind");
            println!("- svelte: SvelteKit project with TypeScript");
            println!("- angular: Angular project with routing and strict mode");
        }
    }
}

fn create_react_project(project_name: &str) {
    println!("Creating React project...");
    let output = Command::new("npx")
        .args(&["create-react-app", project_name])
        .current_dir(".")
        .output()
        .expect("Failed to execute npx create-react-app");
    
    if output.status.success() {
        println!("React project '{}' created successfully!", project_name);
    } else {
        eprintln!("Error creating React project: {}", String::from_utf8_lossy(&output.stderr));
    }
}

fn create_vue_project(project_name: &str) {
    println!("Creating Vue project...");
    let output = Command::new("npm")
        .args(&["create", "vue@latest", project_name, "--", "--typescript"])
        .current_dir(".")
        .output()
        .expect("Failed to execute npm create vue");
    
    if output.status.success() {
        println!("Vue project '{}' created successfully!", project_name);
    } else {
        eprintln!("Error creating Vue project: {}", String::from_utf8_lossy(&output.stderr));
    }
}

fn create_vanilla_project(project_name: &str) {
    println!("Creating Vanilla project...");
    let project_path = Path::new(project_name);
    
    // Create basic HTML structure
    let html_content = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>New Vanilla Project</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            margin: 0;
            padding: 20px;
        }
    </style>
</head>
<body>
    <h1>Hello, World!</h1>
    <p>Edit index.html to start building your project.</p>
    <script src="script.js"></script>
</body>
</html>"#;
    
    fs::write(project_path.join("index.html"), html_content).expect("Failed to create index.html");
    fs::write(project_path.join("script.js"), "console.log('Hello, World!');").expect("Failed to create script.js");
    fs::write(project_path.join("style.css"), "/* Add your styles here */").expect("Failed to create style.css");
    
    // Create package.json
    let package_json = format!(r#"{
  "name": "{}",
  "version": "1.0.0",
  "description": "A new vanilla web project",
  "main": "script.js",
  "scripts": {
    "start": "serve .",
    "dev": "live-server"
  },
  "devDependencies": {
    "serve": "^14.0.0",
    "live-server": "^1.2.0"
  }
}"#, project_name);
    
    fs::write(project_path.join("package.json"), package_json).expect("Failed to create package.json");
    
    println!("Vanilla project '{}' created successfully!", project_name);
}

fn create_next_project(project_name: &str) {
    println!("Creating Next.js project...");
    let output = Command::new("npx")
        .args(&["create-next-app@latest", project_name, "--typescript", "--tailwind", "--eslint"])
        .current_dir(".")
        .output()
        .expect("Failed to execute npx create-next-app");
    
    if output.status.success() {
        println!("Next.js project '{}' created successfully!", project_name);
    } else {
        eprintln!("Error creating Next.js project: {}", String::from_utf8_lossy(&output.stderr));
    }
}

fn create_svelte_project(project_name: &str) {
    println!("Creating Svelte project...");
    let output = Command::new("npx")
        .args(&["sv", "create", project_name, "--ts"])
        .current_dir(".")
        .output()
        .expect("Failed to execute npx sv create");
    
    if output.status.success() {
        println!("Svelte project '{}' created successfully!", project_name);
    } else {
        eprintln!("Error creating Svelte project: {}", String::from_utf8_lossy(&output.stderr));
    }
}

fn create_angular_project(project_name: &str) {
    println!("Creating Angular project...");
    let output = Command::new("npx")
        .args(&["@angular/cli", "new", project_name, "--routing", "--style", "css", "--strict"])
        .current_dir(".")
        .output()
        .expect("Failed to execute npx @angular/cli");
    
    if output.status.success() {
        println!("Angular project '{}' created successfully!", project_name);
    } else {
        eprintln!("Error creating Angular project: {}", String::from_utf8_lossy(&output.stderr));
    }
}