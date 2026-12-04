import { dirname } from 'path';
import type { CoverageReportOptions } from 'monocart-coverage-reports';

// COVERAGE names the report directory (pyscripts/mega_test.py sets it); unset, nothing is collected.
// Shared across the per-test browser collector (fixtures) and `report.ts`: both instantiate
// CoverageReport with these options against the same outputDir, so monocart aggregates every run's
// data from its cache.
export const COVERAGE_DIR = process.env.COVERAGE;

// A source's path from the repo root, the same whichever server built it: a vite dev module's
// sourcemap names its source by file name alone, so it is placed beside the module it was served as;
// a production chunk's names it relative to the chunk. Dependencies keep their path, which the
// filter drops.
function repoPath(filePath: string, distFile?: string): string {
	const full = !filePath.includes('/') && distFile ? `${dirname(distFile)}/${filePath}` : filePath;
	if (full.includes('node_modules')) return full;
	const at = full.search(/(^|\/)src\//);
	return at < 0 ? full : full.slice(at).replace(/^\//, '');
}

export const coverageOptions: CoverageReportOptions = {
	name: 'Rankless integration coverage',
	outputDir: COVERAGE_DIR,
	reports: ['v8', 'console-summary'],
	// The app's modules as the dev server and the production build serve them, not a page's inline script.
	entryFilter: (entry) =>
		!entry.url.includes('node_modules') &&
		/^\/(src|_app\/immutable)\//.test(new URL(entry.url).pathname),
	sourcePath: (filePath, { distFile }) => repoPath(filePath, distFile),
	// Code, not the JSON imports and style modules the dev server also serves as JS.
	sourceFilter: (sourcePath) => /^src\/.*\.(svelte|ts|js)$/.test(sourcePath)
};
