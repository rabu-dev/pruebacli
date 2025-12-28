#!/bin/bash

# A simple bash script to create web projects with different templates
# This serves as an alternative implementation when Rust is not available

show_help() {
    echo "Web Project Creator"
    echo "Usage: $0 [template] [project-name]"
    echo ""
    echo "Available templates:"
    echo "  react   - Create React App project"
    echo "  vue     - Vue 3 project with TypeScript"
    echo "  vanilla - Basic HTML/CSS/JS project"
    echo "  next    - Next.js project with TypeScript"
    echo "  svelte  - SvelteKit project"
    echo "  angular - Angular project"
    echo ""
    echo "Example: $0 react my-awesome-app"
}

create_react() {
    local project_name=$1
    echo "Creating React project: $project_name"
    npx create-react-app "$project_name"
}

create_vue() {
    local project_name=$1
    echo "Creating Vue project: $project_name"
    npm create vue@latest "$project_name" -- --typescript
}

create_vanilla() {
    local project_name=$1
    echo "Creating Vanilla project: $project_name"
    
    mkdir -p "$project_name"
    cd "$project_name"
    
    # Create basic HTML structure
    cat > index.html << 'EOF'
<!DOCTYPE html>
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
</html>
EOF

    # Create basic JS file
    cat > script.js << 'EOF'
console.log('Hello, World!');
EOF

    # Create basic CSS file
    cat > style.css << 'EOF'
/* Add your styles here */
EOF

    # Create package.json
    cat > package.json << EOF
{
  "name": "$project_name",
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
}
EOF

    echo "Vanilla project '$project_name' created successfully!"
}

create_next() {
    local project_name=$1
    echo "Creating Next.js project: $project_name"
    npx create-next-app@latest "$project_name" --typescript --tailwind --eslint
}

create_svelte() {
    local project_name=$1
    echo "Creating Svelte project: $project_name"
    npx sv create "$project_name" --ts
}

create_angular() {
    local project_name=$1
    echo "Creating Angular project: $project_name"
    npx @angular/cli new "$project_name" --routing --style css --strict
}

# Main script logic
if [ $# -eq 0 ]; then
    show_help
    exit 1
fi

TEMPLATE=$1
PROJECT_NAME=$2

if [ "$TEMPLATE" = "help" ] || [ "$TEMPLATE" = "--help" ] || [ "$TEMPLATE" = "-h" ]; then
    show_help
    exit 0
fi

if [ -z "$PROJECT_NAME" ]; then
    echo "Error: Project name is required"
    echo ""
    show_help
    exit 1
fi

case $TEMPLATE in
    "react")
        create_react "$PROJECT_NAME"
        ;;
    "vue")
        create_vue "$PROJECT_NAME"
        ;;
    "vanilla")
        create_vanilla "$PROJECT_NAME"
        ;;
    "next")
        create_next "$PROJECT_NAME"
        ;;
    "svelte")
        create_svelte "$PROJECT_NAME"
        ;;
    "angular")
        create_angular "$PROJECT_NAME"
        ;;
    "help"|"--help"|"-h")
        show_help
        ;;
    *)
        echo "Unknown template: $TEMPLATE"
        echo ""
        show_help
        exit 1
        ;;
esac