import type { AuthorSubject, WorkSubject } from '$lib/wire/rankless_rs/user_ledger';
import { BE_URL } from '$lib/constants';
import { canonicalDoi } from '$lib/utils/identifiers';
import { readManifest } from './manifest';
import type { SessionUserData } from './session';
import type { ResolveAuthorResp, ResolveWorkResp } from '$lib/wire/rankless_server/responses';

export class ResolveError extends Error {
	constructor(
		message: string,
		public readonly status: number = 422
	) {
		super(message);
	}
}

// The run whose data a subject's display snapshot and dm id were read from.
function servedRunId(): string | null {
	return readManifest().run_id || null;
}

async function fetchResolve<T>(
	path: string,
	params: Record<string, string | number | undefined>
): Promise<T | null> {
	const usp = new URLSearchParams();
	for (const [k, v] of Object.entries(params)) {
		if (v !== undefined && v !== '') usp.set(k, String(v));
	}
	const qs = usp.toString();
	if (!qs) return null;
	const resp = await fetch(`${BE_URL}${path}?${qs}`);
	if (resp.status === 200) return (await resp.json()) as T;
	if (resp.status === 404) return null;
	throw new ResolveError(`${path} backend returned ${resp.status}`, 502);
}

export async function resolveWorkSubject(input: {
	wid?: number;
	oa_id?: number;
	doi?: string;
	display_title?: string;
	display_year?: number;
}): Promise<WorkSubject> {
	let live: ResolveWorkResp | null = null;
	if (input.wid !== undefined || input.oa_id !== undefined) {
		live = await fetchResolve<ResolveWorkResp>('/resolve/work', {
			wid: input.wid,
			oa_id: input.oa_id
		});
	}
	const oa_id = live?.oaId ?? input.oa_id ?? null;
	const doi = canonicalDoi(live?.doi || input.doi || '') || null;
	if (oa_id === null && doi === null) {
		throw new ResolveError(
			'work subject needs at least one of: wid, oa_id, doi (UI may be stale — refresh and retry)'
		);
	}
	return {
		oa_id,
		doi,
		dm_id_at_creation: live?.wid ?? input.wid ?? null,
		semantic_id_at_creation: null,
		run_id_at_creation: servedRunId(),
		display_snapshot: {
			title: live?.name ?? input.display_title ?? '',
			year: live?.year ?? input.display_year ?? null
		}
	};
}

export async function resolveAuthorSubject(input: {
	semantic_id?: string;
	orcid?: string;
	oa_id?: number;
	dm_id?: number;
	display_name?: string;
}): Promise<AuthorSubject> {
	const live = await fetchResolve<ResolveAuthorResp>('/resolve/author', {
		semantic_id: input.semantic_id,
		orcid: input.orcid,
		oa_id: input.oa_id,
		dm_id: input.dm_id
	});
	const oa_id = live?.oaId ?? input.oa_id ?? null;
	const orcid = live?.orcid ?? input.orcid ?? null;
	if (oa_id === null && orcid === null) {
		throw new ResolveError(
			'author subject needs at least one of: oa_id, orcid (UI may be stale — refresh and retry)'
		);
	}
	return {
		oa_id,
		orcid,
		dm_id_at_creation: live?.dmId ?? input.dm_id ?? null,
		semantic_id_at_creation: live?.semanticId ?? input.semantic_id ?? null,
		run_id_at_creation: servedRunId(),
		display_snapshot: {
			display_name: live?.name ?? input.display_name ?? ''
		}
	};
}

export type OrcidProfile = { name: string; semanticId: string };

// The profile the backend serves for an ORCID iD: `null` when it has none, `undefined` when it
// cannot be reached or answers an error.
export async function fetchOrcidProfile(
	orcid: string,
	fetchFn: typeof fetch = fetch
): Promise<OrcidProfile | null | undefined> {
	try {
		const resp = await fetchFn(`${BE_URL}/orcid/${encodeURIComponent(orcid)}`);
		if (!resp.ok) return undefined;
		const r = (await resp.json()) as Partial<OrcidProfile> | null;
		return r && { name: r.name ?? '', semanticId: r.semanticId ?? '' };
	} catch {
		return undefined;
	}
}

// The semantic id of the profile a signed-in user owns: the one cached at sign-in, else the
// backend's answer now, since a release can add a profile mid-session; `null` for none,
// `undefined` when the backend cannot say.
export async function ownProfileId(
	user: SessionUserData,
	fetchFn: typeof fetch = fetch
): Promise<string | null | undefined> {
	if (user.semanticId) return user.semanticId;
	const profile = await fetchOrcidProfile(user.orcid, fetchFn);
	return profile && profile.semanticId;
}

// An ORCID iD the backend cannot answer for is left out, so the caller retries it later.
export async function resolveOrcidProfiles(
	orcids: Iterable<string>
): Promise<Map<string, OrcidProfile>> {
	const out = new Map<string, OrcidProfile>();
	await Promise.all(
		[...orcids].map(async (orcid) => {
			const profile = await fetchOrcidProfile(orcid);
			if (profile !== undefined) out.set(orcid, profile ?? { name: '', semanticId: '' });
		})
	);
	return out;
}

// Authorization gate for merge_papers: the actor may only merge papers they authored.
// Throws ResolveError(403) unless `orcid` authored at least one of the given work ids
// (checked against the backend's per-author production set). A work id that can't be
// resolved to a dm_id is unverifiable, so an all-null input fails closed.
export async function assertAuthoredAny(orcid: string, wids: (number | null)[]): Promise<void> {
	const toCheck = wids.filter((w): w is number => typeof w === 'number');
	if (toCheck.length === 0) {
		throw new ResolveError('cannot verify paper authorship (UI may be stale — refresh and retry)');
	}
	const verdicts = await Promise.all(
		toCheck.map((wid) =>
			fetch(`${BE_URL}/authored?orcid=${encodeURIComponent(orcid)}&wid=${wid}`)
				.then((r) => (r.ok ? r.json() : null))
				.then((j: { authored?: boolean } | null) => j?.authored === true)
				.catch(() => false)
		)
	);
	if (!verdicts.some(Boolean)) {
		throw new ResolveError('you can only merge papers you authored', 403);
	}
}
