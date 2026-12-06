import dev from '../src/lib/assets/data/dev.json' with { type: 'json' };
import paths from '../src/lib/assets/data/paths.json' with { type: 'json' };

const E2E_DIR = '.e2e-data';

// E2E_SITE names a deployed site to test in place of a local build, and the login to it is the
// alpha's (`user:password`).
const { E2E_SITE, ALPHA_BASIC_AUTH = '' } = process.env;
const [username, ...password] = ALPHA_BASIC_AUTH.split(':');

export const DEPLOYED = E2E_SITE !== undefined;
export const BASE_URL = E2E_SITE ?? `http://localhost:${dev.previewPort}`;
export const LOGIN = DEPLOYED ? { username, password: password.join(':') } : undefined;

export const siteFetch = (path: string) =>
	fetch(`${BASE_URL}${path}`, {
		headers: DEPLOYED ? { Authorization: `Basic ${btoa(ALPHA_BASIC_AUTH)}` } : {}
	});

// The production server on previewPort, against a scratch user DB + object store, so seeded
// fixtures never land in the real data/ files (which ride the cross-box handoff).
export const E2E_ENV = {
	PORT: String(dev.previewPort),
	ORIGIN: BASE_URL,
	RANKLESS_DB_PATH: `${E2E_DIR}/${paths.db}`,
	MCP_OBJECTS_ROOT: `${E2E_DIR}/${paths.mcpObjects}`
};
