# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
# Frontend (React/Vite)
bun run dev       # Start development server with HMR
bun run build     # TypeScript check + Vite production build
bun run lint      # Run ESLint
bun run preview   # Preview production build

# Rust/WASM Engine (from packages/engine/)
wasm-pack build --target web --out-dir ../engine-bindings

# Run Rust tests
cargo test -p engine
```

## Architecture

This is a React + Rust/WASM monorepo CAD application for geomatics engineers. The app features are:
- Supports coordinate transformations
- Create geometries like points, lines, areas etc.
- Snap to the point while creating line if snapping is active.
- Supports adding, hiding, deleting layers.
- Supports creating geometries to a selected layer.

**Frontend** (`src/`): React 19 app with Vite, TailwindCSS v4, and shadcn/ui components (new-york style). Path alias `@` maps to `src/`.

**Rust Engine** (`packages/engine/`): WASM library built with wasm-bindgen. Contains:
- `geometry/point.rs`: Point struct implementing proj4rs Transform trait
- `proj.rs`: CRS definitions and coordinate transformation using proj4rs

**WASM Bindings** (`packages/engine-bindings/`): Pre-compiled WASM output consumed by the frontend. Import pattern:
```typescript
import init, { greet } from "../packages/engine-bindings";
await init();
```

## Key Dependencies

- **proj4rs**: Rust port of PROJ for coordinate transformations
- **wasm-bindgen**: Rust/JS interop for WASM
- **vite-plugin-wasm** + **vite-plugin-top-level-await**: Enable WASM imports in Vite

## Rules

- **Do not** modify ShadCN components (`./src/components/ui`) directly.
