# web

The pennywise single-page app. It is Svelte 5 and SvelteKit with `adapter-static`. The Rust server in `../server` serves the build.

Run these from the repo root:

```bash
just dev     # dev server with hot reload, /api goes to :8787
just check   # svelte-check
just build   # web build, then the release binary
```

See the top-level [README](../README.md) for setup.
