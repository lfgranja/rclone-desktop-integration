import adapter from '@sveltejs/adapter-auto';

// Tailwind CSS v4 is normative but deferred: no Tailwind plugin or stylesheet
// is configured in this scaffold cycle (T004+). Keep this config minimal.
/** @type {import('@sveltejs/kit').Config} */
const config = {
  kit: {
    adapter: adapter()
  }
};

export default config;
