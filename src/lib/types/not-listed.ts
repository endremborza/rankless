// What OpenAlex answers for a signed-in ORCID iD: the author record it pairs the iD with, none,
// or nothing (a timeout or an error), which the page reads as not knowing.
export type OpenAlexPairing =
	| { status: 'paired'; id: string; name: string; works: number; citations: number }
	| { status: 'unpaired' }
	| { status: 'unknown' };

export const UNKNOWN_PAIRING: OpenAlexPairing = { status: 'unknown' };
