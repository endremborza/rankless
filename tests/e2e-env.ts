import dev from '../src/lib/assets/data/dev.json' with { type: 'json' };
import paths from '../src/lib/assets/data/paths.json' with { type: 'json' };

const E2E_DIR = '.e2e-data';

export const BASE_URL = `http://localhost:${dev.previewPort}`;

// The production server on previewPort, against a scratch user DB + object store, so seeded
// fixtures never land in the real data/ files (which ride the cross-box handoff).
export const E2E_ENV = {
	PORT: String(dev.previewPort),
	ORIGIN: BASE_URL,
	RANKLESS_DB_PATH: `${E2E_DIR}/${paths.db}`,
	MCP_OBJECTS_ROOT: `${E2E_DIR}/${paths.mcpObjects}`
};
