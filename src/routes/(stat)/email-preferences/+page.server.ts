import { redirect } from '@sveltejs/kit';
import { ownProfileId } from '$lib/server/id_resolver';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	if (!locals.user) redirect(302, `/login?returnTo=${encodeURIComponent('/email-preferences')}`);
	return { listed: !!(await ownProfileId(locals.user, fetch)) };
};
