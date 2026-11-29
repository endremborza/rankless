import { MIN_PAGE_CITATIONS, MIN_PAGE_PAPERS, type WorkScreen } from './wire/rankless_rs/metrics';
import type { SearchResult } from './wire/rankless_server/responses';
import type { RootType } from './tree-types';
import { clip } from './utils/cards';

export function isAsciiOnly(str: string) {
	return str.length > 0 && !/[\u0080-\uffff]/.test(str);
}

export function pluralize(word: string, num: number, maxFix = 2) {
	if (num === 1) {
		return `1 ${word}`;
	}
	return `${formatNumber(num, maxFix)} ${word}s`;
}

// "a, b or c" — for a served list that prose has to read out rather than name.
export function listPhrase(items: string[], conjunction = 'or'): string {
	if (items.length === 0) return '';
	if (items.length === 1) return items[0];
	return `${items.slice(0, -1).join(', ')} ${conjunction} ${items[items.length - 1]}`;
}

// Which papers are in the data at all, read out from the served work screen.
export function workScreenPhrase(screen: WorkScreen): string {
	const copies = screen.abstractDoiPrefixes.length
		? ", not an abstracting service's copy of a paper"
		: '';
	return `published ${screen.firstYear}–${screen.finalYear}, not retracted${copies}, categorized by OpenAlex as ${listPhrase(screen.kinds)}, and cited at least ${pluralize('time', screen.minCitations)}`;
}

// What a paper with more authors than a team counts for, read out from the served work screen.
export function teamLimitPhrase(screen: WorkScreen): string {
	return `A paper with more than ${screen.teamLimit} authors is on each of its authors' records in full; an institution is credited with it only when at least 1 in ${screen.teamLimit} of its authors is affiliated there, and it creates no co-author links.`;
}

export const NOT_LISTED_QUESTION = "I'm not on Rankless. How can I be?";

// How a researcher the data filter leaves out gets a profile: every ORCID iD that signs in is kept
// in each release built after it, whatever the author minimums; the FAQ and /not-listed show it.
export function notListedAnswer(screen: WorkScreen): string {
	return `
		Sign in with your ORCID iD. Everyone who has signed in is kept in every data release we build
		afterwards, whatever the author minimums of the <a href="/#data-filter">data filter</a>, so the
		next release adds your profile as long as
		<ul>
			<li>OpenAlex pairs your ORCID iD with your author record, since that is how we find you.
			OpenAlex takes the iD from your papers' metadata, so a record can lack it;
			<a href="https://help.openalex.org/how-to/fixing-authors/" target="_blank">OpenAlex's guide</a>
			shows how to claim your record and set it. A fix there reaches us with the next OpenAlex
			snapshot.</li>
			<li>your record holds at least ${pluralize('paper', MIN_PAGE_PAPERS)} published
			${screen.firstYear}–${screen.finalYear} and ${pluralize('indexed citation', MIN_PAGE_CITATIONS)},
			which every page needs.</li>
		</ul>
		Signed in without a profile, you can ask us to email you once a release adds it.
	`;
}

export function singularize(word: string) {
	return SING_MAP[word] || word.substring(0, word.length - 1);
}

// Steps up a unit while the rounded value reaches `UNIT_STEP`, so a count just under a unit reads as
// one of it; `Number` drops the trailing zero of a whole value.
export function formatNumber(n: number, maxFix: number = 2): string {
	if (n === 0) {
		return '0';
	} else if (n < 1) {
		return n.toFixed(Math.min(2, maxFix));
	} else if (n < 10) {
		const round = n % 1 === 0 ? 0 : maxFix;
		return n.toFixed(round);
	}
	let unit = 0;
	let shown = Math.round(n);
	while (shown >= UNIT_STEP && unit < UNIT_SUFFIXES.length - 1) {
		unit++;
		shown = Number((n / UNIT_STEP ** unit).toFixed(Math.min(1, maxFix)));
	}
	return `${shown}${UNIT_SUFFIXES[unit]}`;
}

export function shownCitations(r: Pick<SearchResult, 'citations' | 'rawCites'>): number {
	return Math.max(r.rawCites ?? 0, r.citations);
}

export function countsText(
	r: Pick<SearchResult, 'papers' | 'citations' | 'rawCites'>,
	rootType: RootType
): string {
	const cites = pluralize('citation', shownCitations(r));
	return rootType === 'hit-papers' ? cites : `${pluralize('paper', r.papers)} · ${cites}`;
}

export function paperMetaText(p: { year: number; citations: number }): string {
	return `${p.year} · ${pluralize('citation', p.citations)}`;
}

export function countedName(name: string, word: string, n: number): string {
	return `${name} (${pluralize(word, n)})`;
}

// A person's last name, the label a crowded co-author graph shows.
export function lastWord(name: string): string {
	const parts = name.split(' ');
	return parts[parts.length - 1];
}

// The day a data run started, from its id (an ISO timestamp): how the site names a release.
export function runDate(runId: string): string {
	return runId.slice(0, 10);
}

// Two-digit year with a leading apostrophe, e.g. 2024 → '24. Keeps dense year axes legible.
export function shortYear(y: number): string {
	return "'" + String(((y % 100) + 100) % 100).padStart(2, '0');
}

export function getStylesForWords(
	words: string[],
	width: number,
	height: number,
	heightMultiplier: number,
	widthMultiplier: number,
	baseFontSize: number,
	horizontalAlign: 'left' | 'center' | 'right',
	bottomAligned: boolean,
	allowRotation: boolean,
	maxFontSize: number
) {
	const horizontal = formatTextToLinesOneWay(
		words,
		width,
		height,
		heightMultiplier,
		widthMultiplier,
		maxFontSize
	);
	let rotate = false;
	let { lines, fontSize } = horizontal;
	if (allowRotation) {
		const vertical = formatTextToLinesOneWay(
			words,
			height,
			width,
			heightMultiplier,
			widthMultiplier,
			maxFontSize
		);
		if (horizontal.fontSize < vertical.fontSize) {
			rotate = true;
			lines = vertical.lines;
			fontSize = vertical.fontSize;
		}
	}

	const translates = [];
	const scale = fontSize / baseFontSize;
	const nLines = lines.length;
	let bottomPad = 0;
	if (!bottomAligned) {
		bottomPad +=
			(height / scale - (nLines + (nLines - 1) * (heightMultiplier - 1)) * baseFontSize) / 2;
	}

	const totalMult = widthMultiplier * baseFontSize;
	const baseGetters = {
		center: (words: string[]) => (-lineLen(words) * totalMult) / 2,
		left: () => 0,
		right: (words: string[]) => -lineLen(words) * totalMult
	};
	const getLineBaseX = baseGetters[horizontalAlign];

	for (const [lineInd, line] of lines.entries()) {
		const y = (lineInd - nLines + 1) * heightMultiplier * baseFontSize - bottomPad;
		const lineBaseX = getLineBaseX(line.words);
		let wordStartInd = 0;
		for (const word of line.words) {
			const x = lineBaseX + wordStartInd * totalMult;
			translates.push(`translate(${x}px, ${y}px)`);
			wordStartInd += word.length + 1;
		}
	}

	return { translates, scale, rotate };
}

// The words with what `layout` makes of them (null when they do not fit): whole when they fit,
// else the longest start of their text that keeps the first word whole and fits with an ellipsis
// after it, else null.
export function cutToFit<T>(
	words: string[],
	layout: (words: string[]) => T | null
): { words: string[]; layout: T } | null {
	const whole = layout(words);
	if (whole !== null) return { words, layout: whole };
	const text = words.join(' ');
	for (let max = text.length - 1; max > words[0].length; max--) {
		const cut = clip(text, max).split(' ');
		const fitted = layout(cut);
		if (fitted !== null) return { words: cut, layout: fitted };
	}
	return null;
}

export function semantify(s: string, rootType: RootType, bds: string[], depth: number) {
	let map: Record<string, SemNode> | undefined = SEM_MAP[rootType];
	for (let i = 0; i < depth; i++) {
		if (map == undefined) {
			return s;
		}
		map = map[bds[i]]?.children;
	}
	if (map == undefined) {
		return s;
	}
	return map[s]?.semantic || s;
}

export function eTypeFromBdDesc(bdDesc: string): RootType {
	return bdDesc.split('-')[0] as RootType;
}

export function semOptioned(semId: string, bdDesc: string) {
	const suffix = singularize(eTypeFromBdDesc(bdDesc));
	return `${semId} <${suffix}>`;
}

export function prettifyRoot(rt: RootType): string {
	if (rt === 'sources') return 'journals';
	if (rt === 'subfields') return 'fields';
	return rt;
}

const ROOT_EMOJI: Record<RootType, string> = {
	authors: '👤',
	institutions: '🏛️',
	sources: '📚',
	countries: '🌍',
	subfields: '🔬',
	'hit-papers': '📄'
};

export function rootEmoji(rt: RootType): string {
	return ROOT_EMOJI[rt] ?? '';
}

export function getSpecDesc(rate: number) {
	let desc = 'Average';
	if (rate > SPEC_BPS[2]) {
		desc = 'Very High';
	} else if (rate > SPEC_BPS[1]) {
		desc = 'High';
	} else if (rate < SPEC_BPS[0]) {
		desc = 'Low';
	}
	return desc;
}

// The words broken into the lines that fit them at the largest font size, at most
// `maxFontSize`: the fewest lines that reach it.
function formatTextToLinesOneWay(
	words: string[],
	width: number,
	height: number,
	heightMultiplier: number,
	widthMultiplier: number,
	maxFontSize: number
) {
	let numOfLines = 1;
	const totalLength = lineLen(words);
	let lines = [{ words, length: totalLength }];
	let maxLineLen,
		widthBasedFontSize,
		heightBasedFontSize,
		fontSize: number = 0;
	for (let iter = 0; iter < 7; iter++) {
		maxLineLen = lines.reduce((a, b) => Math.max(a, b.length), -Infinity);
		widthBasedFontSize = width / (maxLineLen * widthMultiplier);
		heightBasedFontSize = getDimBasedSize(height, heightMultiplier, numOfLines);
		fontSize = Math.min(widthBasedFontSize, heightBasedFontSize);
		if (fontSize >= maxFontSize) return { lines, fontSize: maxFontSize };
		if (
			lines.length === words.length ||
			fontSize >= getDimBasedSize(height, heightMultiplier, numOfLines + 1)
		) {
			return { lines, fontSize };
		}
		lines = splitToLines(words, totalLength, numOfLines + 1);
		if (numOfLines === lines.length) {
			break;
		}
		numOfLines = lines.length;
	}
	return { lines, fontSize };
}

function splitToLines(words: string[], stringLength: number, numOfLines: number) {
	const lines = [];
	let line = [];
	let lineLen = 0;
	const maxPossLineLen = (stringLength / numOfLines) * 1.25;
	for (const word of words) {
		lineLen += word.length + 1;

		if (lineLen > maxPossLineLen && line.length > 0) {
			lines.push({ words: line, length: lineLen - word.length - 2 });
			line = [];
			lineLen = word.length + 1;
		}
		line.push(word);
	}
	if (line.length > 0) {
		lines.push({ words: line, length: lineLen - 1 });
	}
	return lines;
}

function getDimBasedSize(dimSize: number, dimMultiplier: number, numOfLines: number) {
	return dimSize / (1 + (numOfLines - 1) * dimMultiplier);
}

function lineLen(words: string[]) {
	return words.reduce((x, y) => x + y.length + 1, 0) - 1;
}

function productionSemantics(rootType: RootType, rootName: string) {
	let prefix = 'papers';
	if (rootType === 'hit-papers') {
		prefix = '';
	}
	return {
		authors: `${prefix} produced by ${rootName}`,
		countries: `${prefix} produced by authors working at institutions in ${rootName}`,
		institutions: `${prefix} affiliated with ${rootName} at the time of their publication`,
		sources: `${prefix} published in ${rootName}`,
		'hit-papers': `${prefix} ${rootName}`,
		subfields: `${prefix} covering ${rootName}`
	}[rootType];
}

export function getNetworkText(
	rootType: RootType,
	rootName: string,
	isSpec: boolean,
	sourceSide: boolean
) {
	let midNodeExp = 'that tend to cite the';
	let midPrefix = 'impact of';
	if (sourceSide) {
		midNodeExp = 'of impactful';
		midPrefix = 'distribution of';
	}
	const lines = [
		`This network shows the ${midPrefix} ${productionSemantics(rootType, rootName)}.`,
		'Nodes represent research fields, and links connect fields that are likely to share authors.',
		`Colored nodes show fields ${midNodeExp} ${productionSemantics(rootType, rootName)}.`
	];
	if (rootType === 'authors') {
		lines.push(`The network helps show where ${rootName} may publish in the future.`);
	}
	if (rootType === 'countries') {
		lines.push(`The network helps show where authors in ${rootName} may publish in the future.`);
	}
	if (sourceSide)
		lines.push(
			'Since papers are assigned to multiple fields, the same paper can appear as cited in multiple nodes.'
		);
	return lines.join(' ');
}

export function getMapText(
	rootType: RootType,
	rootName: string,
	isSpec: boolean,
	sourceSide: boolean
) {
	const specExplIn = sourceSide
		? "country's share of papers is larger"
		: `country cites ${rootName} more`;
	const specExpl = `(numbers larger than one mean the ${specExplIn} than expected)`;
	let midPrefix = '';
	if (!isSpec && sourceSide) {
		midPrefix =
			'It shows the number of citations received by papers published by authors working in each country. ';
	} else if (isSpec && !sourceSide) {
		midPrefix = '';
	} else if (!isSpec && !sourceSide) {
		midPrefix =
			'It shows the number of citations coming from papers published by authors working in each country. ';
	}
	const [geoNoun, subject] = sourceSide ? ['distribution', 'papers'] : ['impact', 'citations'];
	const geoPrefix = `This map shows the geographic ${geoNoun} of `;
	const specPref = isSpec
		? 'This is a graph of specialization, which compares'
		: 'You can also color the map by specialization and compare';
	const rootPref = rootSemanticPrefix(rootType, sourceSide);
	const fullSpecSuffix = ` ${midPrefix}${specPref} the number of ${rootPref} ${rootName} with the expected number of ${subject} based on a country's size and research output ${specExpl}.`;

	return (
		geoPrefix +
		{
			authors: `${rootName}'s research.`,
			countries: `research produced by institutions in ${rootName}.`,
			institutions: `research produced by authors working at ${rootName}.`,
			sources: `research published in ${rootName}.`,
			subfields: `research in ${rootName}.`,
			'hit-papers': `${rootName}.`
		}[rootType] +
		fullSpecSuffix
	);
}

function rootSemanticPrefix(rootType: RootType, sourceSide: boolean) {
	const citePref = 'citations received by';
	if (sourceSide) {
		return {
			authors: 'papers authored by',
			countries: 'papers written in collaboration with authors working in',
			institutions: 'papers written in collaboration with authors working at',
			sources: 'papers published in',
			'hit-papers': 'the paper',
			subfields: 'papers about'
		}[rootType];
	} else {
		return (
			citePref +
			{
				authors: '',
				countries: ' papers from institutions in',
				institutions: ' papers produced at',
				sources: ' papers published in',
				'hit-papers': '',
				subfields: ' papers about'
			}[rootType]
		);
	}
}

export const SEMANTIC_CONF = {
	authors: {
		prefix: '👤',
		start: 'Papers by'
	},
	institutions: {
		prefix: '🏛',
		start: 'Scholars at'
	},
	sources: {
		prefix: '📖',
		start: 'Papers in'
	},
	countries: {
		prefix: '🌍',
		start: 'Scholars in'
	},
	subfields: {
		prefix: '💡',
		start: 'Papers covering'
	},
	'hit-papers': {
		prefix: '📃',
		start: 'The Paper'
	}
};

export const SPEC_BPS = [0.75, 1.2, 2.5];
const UNIT_STEP = 1e3;
const UNIT_SUFFIXES = ['', 'k', 'M', 'B'];
const SING_MAP: Record<string, string> = { countries: 'country' };
type SemNode = { semantic?: string; children?: Record<string, SemNode> };

const CO_FAL = 'are cited by authors working in';
const SPEC = 'specifically';

const SEM_MAP: Partial<Record<RootType, Record<string, SemNode>>> = {
	authors: {
		'subfields-true': {
			children: {
				'works-true': {
					children: {
						'countries-false': {
							children: { 'institutions-false': { semantic: 'at' } },
							semantic: CO_FAL
						}
					},
					semantic: 'specifically'
				},
				'countries-false': {
					children: {
						'institutions-false': {
							children: { 'subfields-false': { semantic: 'working on' } },
							semantic: 'at'
						}
					},
					semantic: CO_FAL
				},
				'subfields-false': {
					children: { 'topics-false': { semantic: 'specifically' } },
					semantic: 'are cited by papers on'
				}
			},
			semantic: 'about'
		},
		'countries-false': {
			children: {
				'subfields-false': {
					children: { 'topics-false': { semantic: 'specifically' } },
					semantic: 'working on'
				},
				'institutions-false': {
					children: {
						'subfields-false': {
							children: { 'topics-false': { semantic: 'specifically' } },
							semantic: 'working on'
						}
					},
					semantic: 'at'
				}
			},
			semantic: CO_FAL
		},
		'sources-true': {
			children: {
				'works-true': {
					children: {
						'countries-false': {
							children: { 'institutions-false': { semantic: 'at' } },
							semantic: CO_FAL
						}
					},
					semantic: SPEC
				},
				'subfields-true': {
					children: { 'countries-false': { semantic: CO_FAL } },
					semantic: 'about'
				}
			},
			semantic: 'published in'
		},
		'authors-true': {
			children: {
				'works-true': {
					children: { 'subfields-false': { semantic: 'are cited by papers covering' } },
					semantic: SPEC
				},
				'countries-false': {
					children: { 'institutions-false': { semantic: 'specifically at' } },
					semantic: 'are cited by authors working in'
				}
			},
			semantic: 'co-authored with'
		}
	},
	institutions: {
		'subfields-true': {
			children: {
				'subfields-false': {
					children: { 'topics-false': { semantic: ' in particular' } },
					semantic: 'are cited by authors working on'
				},
				'countries-false': {
					children: {
						'institutions-false': {
							children: {
								'subfields-false': { semantic: 'working on' },
								'sources-false': { semantic: 'published in' }
							},
							semantic: 'working at'
						}
					},
					semantic: 'are cited by authors working in'
				}
			},
			semantic: 'working on'
		},
		'subfields-false': {
			children: {
				'sources-false': {
					children: { 'topics-false': { semantic: 'covering' } },
					semantic: 'published in'
				}
			},
			semantic: 'are cited by papers on'
		},
		'authors-true': {
			children: {
				'countries-false': {
					children: { 'institutions-false': { semantic: 'working at' } },
					semantic: 'are cited by authors working in'
				}
			},
			semantic: 'specifically'
		},
		'sources-false': {
			children: {
				'countries-false': {
					children: { 'subfields-false': { semantic: 'covering' } },
					semantic: 'written by authors in'
				}
			},
			semantic: 'are cited by papers published in'
		},
		'qs-true': {
			children: {
				'sources-true': {
					children: {
						'subfields-false': {
							children: { 'countries-false': { semantic: 'working in' } },
							semantic: 'get cited by authors covering'
						}
					},
					semantic: 'specifically in'
				}
			},
			semantic: 'publish in journals categorized as'
		},
		'countries-false': {
			children: {
				'institutions-false': {
					children: {
						'subfields-false': {
							children: { 'topics-false': { semantic: 'specifically' } },
							semantic: 'working on'
						}
					},
					semantic: 'at'
				}
			},
			semantic: 'are cited by authors working in'
		},
		'countries-true': {
			children: {
				'subfields-true': {
					children: { 'institutions-true': { semantic: 'working at' } },
					semantic: 'working on'
				}
			},
			semantic: 'collaborate with authors working in'
		}
	},
	sources: {
		'subfields-true': {
			children: {
				'countries-false': {
					children: {
						'institutions-false': {
							children: { 'sources-false': { semantic: 'who published in' } },
							semantic: 'at'
						}
					},
					semantic: 'are cited by authors working in'
				}
			},
			semantic: 'covering'
		},
		'countries-true': {
			children: {
				'institutions-true': {
					children: { 'subfields-true': { semantic: 'on' } },
					semantic: 'at'
				}
			},
			semantic: 'are written by authors working in'
		},
		'sources-false': {
			children: {
				'countries-false': {
					children: { 'subfields-false': { semantic: 'working on' } },
					semantic: 'written by authors working in'
				}
			},
			semantic: 'are cited by papers published in'
		}
	},
	countries: {
		'institutions-true': {
			children: {
				'subfields-true': {
					children: {
						'countries-false': {
							children: { 'institutions-false': { semantic: 'at' } },
							semantic: 'are cited by authors working in'
						}
					},
					semantic: 'working on'
				},
				'sources-true': {
					children: {
						'subfields-true': {
							children: { 'countries-false': { semantic: CO_FAL } },
							semantic: 'writing about'
						}
					},
					semantic: 'publishing in'
				}
			},
			semantic: 'working at'
		},
		'countries-true': {
			children: {
				'institutions-true': {
					children: { 'subfields-true': { semantic: 'writing about' } },
					semantic: 'at'
				}
			},
			semantic: 'collaborate with authors in'
		},
		'countries-false': {
			children: {
				'subfields-false': {
					children: { 'institutions-false': { semantic: 'at' } },
					semantic: 'working on'
				}
			},
			semantic: 'are cited by authors working in'
		}
	},
	subfields: {
		'topics-true': {
			children: {
				'countries-true': {
					children: { 'institutions-true': { semantic: 'at' } },
					semantic: 'written by authors in'
				}
			},
			semantic: SPEC
		},
		'sources-true': {
			children: {
				'countries-true': {
					children: { 'institutions-true': { semantic: 'at' } },
					semantic: 'by authors working in'
				}
			},
			semantic: 'are published in'
		},
		'countries-false': {
			children: {
				'subfields-false': {
					children: { 'topics-false': { semantic: SPEC } },
					semantic: 'working on'
				}
			},
			semantic: 'are cited by authors working in'
		}
	},
	'hit-papers': {
		'subfields-false': {
			children: {
				'sources-false': {
					children: { 'topics-false': { semantic: 'covering' } },
					semantic: 'published in'
				}
			},
			semantic: 'is cited by papers on'
		},
		'countries-false': {
			children: {
				'subfields-false': {
					children: { 'topics-false': { semantic: SPEC } },
					semantic: 'working on'
				}
			},
			semantic: 'is cited by authors working in'
		}
	}
};
