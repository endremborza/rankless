import type { PlaywrightTestConfig } from '@playwright/test';
import dev from './src/lib/assets/data/dev.json' with { type: 'json' };
import { BASE_URL, DEPLOYED, E2E_ENV, LOGIN } from './tests/e2e-env';

// The suite runs on the production server (`bun run build/`, as the frontend unit runs it) on
// previewPort. With COVERAGE set the build carries inline sourcemaps and the specs collect browser
// coverage (tests/coverage/).
const config: PlaywrightTestConfig = {
	webServer: DEPLOYED
		? undefined
		: {
				command: 'bun tests/seed-game.ts && bun run build && bun run build/',
				port: dev.previewPort,
				timeout: 180_000,
				env: E2E_ENV
			},
	use: { baseURL: BASE_URL, httpCredentials: LOGIN },
	testDir: 'tests',
	testMatch: /(.+\.)?(test|spec)\.[jt]s/,
	// ledger.spec.ts is an integration test driven by pyscripts/mega_test.py via
	// playwright.ledger.config.ts (needs a live backend + a pipeline run between
	// its two phases). Exclude it from the standalone `bun run test` suite. The game spec
	// plays on seeded cards and stores its runs, so it stays off a deployed site's user DB.
	testIgnore: ['ledger.spec.ts', ...(DEPLOYED ? ['game-geo.spec.ts'] : [])]
};

export default config;
