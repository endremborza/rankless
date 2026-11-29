import { error, redirect } from '@sveltejs/kit';
import { ownProfileId } from '$lib/server/id_resolver';
import { safeReturnTo } from '$lib/server/session';
import type { PageServerLoad } from './$types';

// A sign-in whose ORCID iD has no profile lands here; one that has a profile, now or since a
// release added it, goes to it.
export const load: PageServerLoad = async ({ locals, url, fetch }) => {
	if (!locals.user) redirect(302, `/login?returnTo=${encodeURIComponent('/not-listed')}`);
	const own = await ownProfileId(locals.user, fetch);
	if (own === undefined)
		error(503, 'Could not reach the Rankless backend to look up your profile.');
	if (own) redirect(302, `/authors/${own}`);
	const returnTo = safeReturnTo(url.searchParams.get('returnTo'));
	return { continueTo: new URL(returnTo, url).pathname === url.pathname ? '/' : returnTo };
};
