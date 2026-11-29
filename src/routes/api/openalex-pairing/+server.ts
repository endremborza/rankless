import { json } from '@sveltejs/kit';
import type { RequestEvent } from '@sveltejs/kit';
import { env } from '$env/dynamic/private';
import { fetchOpenAlexPairing } from '$lib/server/enrich';
import { UNKNOWN_PAIRING } from '$lib/types/not-listed';

export async function GET({ locals }: RequestEvent) {
	if (!locals.user) return json({ error: 'Unauthorized' }, { status: 401 });
	const pairing = await fetchOpenAlexPairing(locals.user.orcid, env.OPENALEX_API_KEY).catch((e) => {
		console.error('OpenAlex pairing lookup failed:', e);
		return UNKNOWN_PAIRING;
	});
	return json(pairing);
}
