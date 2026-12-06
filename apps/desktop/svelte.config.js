import adapter from '@sveltejs/adapter-static';

// The desktop shell is a SPA embedded by Tauri (`frontendDist: ../dist`), so
// the static adapter must emit a fallback `index.html` there — adapter-auto
// emits no HTML shell in a bare build, which left release binaries showing
// "asset not found: index.html" (found by the cycle-047 clean-install probe).
// Tailwind CSS v4 is normative but deferred: no Tailwind plugin or stylesheet
// is configured in this scaffold cycle (T004+). Keep this config minimal.
/** @type {import('@sveltejs/kit').Config} */
const config = {
  kit: {
    adapter: adapter({
      pages: 'dist',
      assets: 'dist',
      fallback: 'index.html',
      strict: false,
    })
  }
};

export default config;
