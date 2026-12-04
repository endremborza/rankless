import { writeFileSync } from 'fs';
import { CoverageReport } from 'monocart-coverage-reports';
import { COVERAGE_DIR, coverageOptions } from './options';

// Renders the report from the browser coverage every Playwright run since the directory was emptied
// added (tests/coverage/fixtures.ts), and writes its totals to summary.json.
if (!COVERAGE_DIR) throw new Error('COVERAGE names no report directory');
const results = await new CoverageReport(coverageOptions).generate();
if (!results) throw new Error(`no browser coverage cached in ${COVERAGE_DIR}`);
writeFileSync(`${COVERAGE_DIR}/summary.json`, JSON.stringify(results.summary));
