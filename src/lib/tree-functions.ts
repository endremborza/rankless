import type {
	AttributeLabels,
	BreakdownSpec,
	TreeResponse,
	TreeSpec
} from '$lib/wire/rankless_trees/io';
import { TREE_SPECS } from '$lib/wire/rankless_server/responses';
import { base } from '$app/paths';
import type * as tt from '$lib/tree-types';
import { DEFAULT_LIMIT_N, MAX_LEVEL_COUNT, ENTITY_TYPES, isEntityType } from './constants';
import { getSpecMetricObject } from './metric-calculation';
import { getExternalUrl } from './route-functions';

export const DEFAULT_CONTROL_SPEC: tt.ControlSpec = {
	include: [],
	exclude: [],
	limit: DEFAULT_LIMIT_N,
	showTop: true,
	sizeBase: 'specialization'
};
export const MAX_COUNT_FLAT = 300;
export const UNKNOWN_NAME = 'Unknown';
// Countries' and subfields' trees open on recent years: the year break at this position.
const RECENT_YEAR_BREAK = 7;

type LevelNodeDescription = { path: tt.PathInTree; node: tt.ResponseNode; derivedWeight: number };

export function getDefaultLevelSpecs() {
	return Array(MAX_LEVEL_COUNT)
		.fill(0)
		.map(() => {
			return {
				totalSize: 0,
				topOffset: 0,
				levelOptions: [],
				isVisible: false
			};
		});
}

export function getTreeIndsByEntityType(specs: TreeSpec[]): tt.IndsByEntityType {
	const out = Object.fromEntries(
		ENTITY_TYPES.map((e) => [e, []])
	) as unknown as tt.IndsByEntityType;
	for (let i = 0; i < specs.length; i++) {
		const aType = specs[i].breakdowns[0].attributeType;
		if (isEntityType(aType)) out[aType].push(i);
	}
	return out;
}

export function getDefaultBreakdowns(treeSpec: TreeSpec) {
	const out: tt.SelectedBreakdowns = [];
	for (let i = 0; i < MAX_LEVEL_COUNT; i++) {
		if (i >= treeSpec.breakdowns.length) break;
		const bdId = idFromBd(treeSpec.breakdowns[i] || {});
		out.push(bdId);
	}
	return out;
}

export function getDefaultControlSpecs(spec: boolean): tt.FullControlSpecs {
	return {
		globalLimit: 10,
		globalSizeBase: spec ? 'specialization' : 'volume',
		levelSpecs: Array(MAX_LEVEL_COUNT)
			.fill(0)
			.map(() => {
				return { ...DEFAULT_CONTROL_SPEC, include: [], exclude: [] };
			})
	};
}

export function getBreakdownOptions(
	rootType: tt.RootType,
	maxD: number = MAX_LEVEL_COUNT,
	minD: number = 2
) {
	//TODO: this should be cached, its just clutter
	const entityTreeSpecs = TREE_SPECS.specs[rootType];
	const entries = [];
	for (let i = 0; i < entityTreeSpecs.length; i++) {
		const v = entityTreeSpecs[i];
		let valid = true;
		for (const bd of v.breakdowns) {
			if (!isEntityType(bd.attributeType)) valid = false;
		}
		if (!valid) continue;
		if (v.breakdowns.length >= minD) entries.push([i, v] as [number, TreeSpec]);
	}
	return fillBreakdownOptions(entries, maxD);
}

export function fillBreakdownOptions(
	specsEnum: ArrayIterator<[number, TreeSpec]> | [number, TreeSpec][],
	maxD: number = MAX_LEVEL_COUNT
) {
	const out: tt.BreakdownOptions = {};
	for (const [i, v] of specsEnum) {
		let boObj = out;
		for (const [bi, bd] of v.breakdowns.entries()) {
			if (bi >= maxD) break;
			const bDef = idFromBd(bd);
			if (!(bDef in boObj)) {
				boObj[bDef] = { children: {}, treeSpecs: [] };
			}
			boObj[bDef].treeSpecs.push(i);
			boObj = boObj[bDef].children;
		}
	}
	return out;
}

export function idFromBd(bd: BreakdownSpec): string {
	return `${bd.attributeType}-${bd.sourceSide}`;
}

// The single encoding layer for semantic ids: a stored id is raw text (DOIs carry '/', '%', '#'),
// so every id that reaches a URL is encoded here exactly once and decoded exactly once by whoever
// reads it back — axum's Path extractor for the backend, SvelteKit's router for a site path.
export function encodeSemanticId(s: string) {
	return encodeURIComponent(s);
}

export function viewBeUrl(root: string, conf: tt.FullTreeConfig): string {
	const encodedSemId = encodeSemanticId(conf.semanticId);
	return `${root}/views/${conf.rootType}/${encodedSemId}`;
}

export function treeBeUrl(
	root: string,
	conf: tt.FullTreeConfig,
	shallow: undefined | number = undefined
): string {
	const encodedSemId = encodeSemanticId(conf.semanticId);
	let url = `${root}/trees/${conf.rootType}/${encodedSemId}?tid=${conf.treeId}&year=${conf.year}`;
	if (shallow != undefined) {
		url += `&shallow=${shallow}`;
	}
	if (conf.wide) {
		url += `&wide=true`;
	}
	return url;
}

// The tree endpoint answers `null` for a tree it cannot serve, so that is a failure like a bad status.
export async function fetchTree(
	root: string,
	conf: tt.FullTreeConfig,
	shallow?: number
): Promise<TreeResponse> {
	const url = treeBeUrl(root, conf, shallow);
	const res = await fetch(url);
	const resp: TreeResponse | null = res.ok ? await res.json() : null;
	if (resp == null) throw new Error(`no tree from ${url} (status ${res.status})`);
	return resp;
}

export function entToDirectedLink(
	e: { rootType: tt.RootType; semanticId: string },
	dir: string
): string {
	return `${base}${dir}${getEntityPath(e.rootType, e.semanticId)}`;
}

export function entToLink(e: { rootType: tt.RootType; semanticId: string }): string {
	return entToDirectedLink(e, '');
}

// The site route is a rest param, so '/' stays a real separator and only the segments are encoded.
export function getEntityPath(rootType: tt.RootType, semanticId: string) {
	return `/${rootType}/${semanticId.split('/').map(encodeSemanticId).join('/')}`;
}

export function externalEntityUrl(rootType: tt.RootType, semanticId: string): string {
	return getExternalUrl(getEntityPath(rootType, semanticId));
}

export function decorBaseLink(
	url: string,
	conf: tt.FullTreeConfig,
	selectionState: tt.BareNode
): string {
	const params = [];
	if (conf.year !== getDefaultYear(conf.rootType)) {
		params.push(`since=${conf.year}`);
	}
	if (conf.treeId !== 0) {
		params.push(`tree=${conf.treeId + 1}`);
	}
	const selConfStr = nodeToConfStr(selectionState);
	if (selConfStr.length > 0) {
		params.push(`paths=${selConfStr}`);
	}

	if (params.length > 0) {
		url += '?' + params.join('&');
	}
	return url;
}

export function toLinkWithParams(conf: tt.FullTreeConfig, selectionState: tt.BareNode): string {
	const url = entToLink({ rootType: conf.rootType, semanticId: conf.semanticId });
	return decorBaseLink(url, conf, selectionState);
}

export function parseLinkWithParams(params: URLSearchParams, rootType: tt.RootType): tt.ShareSpec {
	const year = parseInt(params.get('since') || getDefaultYear(rootType).toString());
	let treeId = parseInt(params.get('tree') || '1') - 1 || 0;
	const nTrees = TREE_SPECS.specs[rootType].length;
	if (treeId < 0 || treeId >= nTrees) {
		treeId = 0;
	}
	const selectionStateStr = params.get('paths') || '';
	const selectionState = nodeFromConfStr(selectionStateStr);
	return { year, treeId, selectionState };
}

// The year a root type's tree opens on, one of the year breaks: the first, which keeps the whole
// record, or a recent one for countries and subfields.
export function getDefaultYear(rt: tt.RootType): number {
	if (['authors', 'sources', 'institutions', 'hit-papers'].includes(rt)) {
		return TREE_SPECS.yearBreaks[0];
	}
	return TREE_SPECS.yearBreaks[RECENT_YEAR_BREAK];
}

// The year breaks a tree's "since" picker offers.
export const SINCE_YEARS = TREE_SPECS.yearBreaks.map((y) => [y, String(y)] as const);

export function hasYearFilter(rt: tt.RootType): boolean {
	return rt !== 'hit-papers';
}

// A caption names its year only when it leaves out part of the record.
export function captionsYear(rt: tt.RootType, year: number): boolean {
	return hasYearFilter(rt) && year > TREE_SPECS.yearBreaks[0];
}

function nodeToConfStr(node: tt.BareNode): string {
	const l1cs = [];
	const l2cs = [];
	for (const [ck, cv] of Object.entries(node.children || {})) {
		l1cs.push(ck);
		l2cs.push(cv);
	}
	const l1 = l1cs.join('l');
	return l1;
}

function nodeFromConfStr(confStr: string): tt.BareNode {
	const node: { children: Record<number, tt.BareNode> } = { children: {} };
	const levels = confStr.split('x');
	const l1 = levels[0] || '';
	let i = 0;
	for (const e of l1.split('l')) {
		const c = parseInt(e);
		if (c > 0) {
			node.children[c] = { children: {} };
			i += 1;
		}
		if (i > 4) {
			break;
		}
	}
	return node;
}

export function pruneTree(tree: tt.BareNode, depth: number): tt.BareNode {
	if (depth === 0) {
		return { children: {} };
	}
	return {
		children: Object.fromEntries(
			Object.entries(tree.children || {}).map(([k, v]) => [k, pruneTree(v, depth - 1)])
		)
	};
}

export function intersectionTree(smallerTree: tt.BareNode, biggerTree: tt.BareNode): tt.BareNode {
	const children: Record<number, tt.BareNode> = {};
	if (smallerTree.children == undefined || biggerTree.children == undefined) {
		return { children };
	}
	for (const kStr of Object.keys(smallerTree.children)) {
		if (Object.keys(biggerTree.children).includes(kStr)) {
			const k = parseInt(kStr);
			children[k] = intersectionTree(smallerTree.children[k], biggerTree.children[k] || {});
		}
	}
	return { children };
}

export function deriveVisibleTree(
	root: tt.ResponseNode,
	controls: tt.FullControlSpecs,
	selections: tt.BareNode,
	attributeLabels: AttributeLabels,
	treeSpec: TreeSpec
): tt.TreeInfo {
	const allLevelNodes = flatFilter(root, controls, selections, treeSpec, attributeLabels);

	const meta: tt.DerivedLevelInfo[] = [{ totalNodes: 1, totalWeight: root.linkCount }];
	const tree: tt.EmbeddedNode = {
		name: '',
		weight: root.linkCount,
		isSelected: true,
		children: {},
		childrenSumWeight: 0,
		totalOffsetOnLevel: { weight: 0, rank: 0 },
		totalOffsetAmongSiblings: { weight: 0, rank: 0 },
		scaleEnds: { min: 0, max: 1, mid: 0.5 }
	};

	const getParent = (n: LevelNodeDescription) => getNodeByPath(n.path.slice(0, -1), tree);
	const getParentPathStr = (n: LevelNodeDescription) => n.path.slice(0, -1).join('-');

	for (const levelDesc of allLevelNodes.slice(1)) {
		let levelWeight = 0;
		let levelRank = 0;
		const childrenCounts: tt.OMap<number> = {};
		const sortedLevelDesc: LevelNodeDescription[] = [];

		const orderFun = (l: LevelNodeDescription, r: LevelNodeDescription) => {
			const lParent = getParent(l);
			const rParent = getParent(r);
			if (lParent?.totalOffsetOnLevel.rank === rParent?.totalOffsetOnLevel.rank) {
				const order = r.derivedWeight - l.derivedWeight;
				if (order !== 0) return order;
				return lastE(l.path) > lastE(r.path) ? -1 : 1;
			}
			return (lParent?.totalOffsetOnLevel.rank || 0) - (rParent?.totalOffsetOnLevel.rank || 0);
		};

		for (const preSortNodeDesc of levelDesc) {
			const parentPath = getParentPathStr(preSortNodeDesc);
			childrenCounts[parentPath] = (childrenCounts[parentPath] || 0) + 1;
			insertKeepingOrder(preSortNodeDesc, sortedLevelDesc, orderFun);
		}
		for (const nodeDesc of sortedLevelDesc) {
			const parent = getParent(nodeDesc);
			const nChildren = childrenCounts[getParentPathStr(nodeDesc)];
			if (parent?.children != undefined) {
				const scaleStep = (parent?.scaleEnds.max - parent?.scaleEnds.min) / (nChildren || 1);
				const childId = lastE(nodeDesc.path);
				const rank = Object.keys(parent.children).length;
				const scaleMin = parent.scaleEnds.min + (rank || 0) * scaleStep;
				const scaleMax = scaleMin + scaleStep;

				parent.children[childId] = {
					name: getChildName(nodeDesc.path, attributeLabels, treeSpec),
					weight: nodeDesc.derivedWeight,
					isSelected: isPathInTree(nodeDesc.path, selections),
					children: {},
					childrenSumWeight: 0,
					totalOffsetOnLevel: { weight: levelWeight, rank: levelRank },
					totalOffsetAmongSiblings: { weight: parent.childrenSumWeight, rank },
					scaleEnds: { min: scaleMin, max: scaleMax, mid: (scaleMax + scaleMin) / 2 }
				};
				parent.childrenSumWeight += nodeDesc.derivedWeight;
				levelWeight += nodeDesc.derivedWeight;
				levelRank += 1;
			}
		}
		meta.push({ totalWeight: levelWeight, totalNodes: levelRank });
	}
	return { tree, meta };
}

function flatFilter(
	root: tt.ResponseNode,
	controls: tt.FullControlSpecs,
	selections: tt.BareNode,
	treeSpec: TreeSpec,
	attributeLabels: AttributeLabels
): LevelNodeDescription[][] {
	//on each level: (excluded ones should already not be there)
	//collect selected ones
	//collect the spec included ones
	//collect the extreme1
	//go while unfilled

	const outNodes: LevelNodeDescription[][] = [[{ path: [], node: root, derivedWeight: 0 }]];
	if (treeSpec == undefined) return outNodes;

	function getDenomWeight(path: tt.PathInTree) {
		return getNodeByPath(path.slice(0, denomIndex), root)?.linkCount || 0;
	}

	let denomIndex = 0;

	LevelLoop: for (
		let i = 0;
		i < Math.min(controls.levelSpecs.length, treeSpec.breakdowns.length);
		i++
	) {
		const controlSpec = controls.levelSpecs[i];
		let remainingCount = controls.globalLimit || controlSpec.limit;
		const sizeBase = controls.globalSizeBase || controlSpec.sizeBase;
		const lastLevelNodes = outNodes[i];
		const thisLevelNodes: LevelNodeDescription[] = [];
		const includedPaths = new Set();
		const entityKind = treeSpec.breakdowns[i].attributeType;
		denomIndex = treeSpec.breakdowns[i].specDenomInd;

		const weightDerivation =
			sizeBase === 'volume'
				? (node: tt.ResponseNode, childId: number) => (childId === 0 ? 0 : node?.linkCount || 0)
				: (node: tt.ResponseNode, childId: number, denominatorWeight: number) =>
						childId === 0
							? 0
							: getSpecMetricObject(node, denominatorWeight, attributeLabels[entityKind], childId)
									.specMetric;

		const isBetterExtreme = controlSpec.showTop
			? (l: LevelNodeDescription, r: LevelNodeDescription) => l.derivedWeight - r.derivedWeight
			: (l: LevelNodeDescription, r: LevelNodeDescription) => r.derivedWeight - l.derivedWeight;

		const pushFun = (parent: LevelNodeDescription, childId: number) => {
			if (controlSpec.exclude.includes(childId)) return;
			const path = [...parent.path, childId];
			const node = (parent.node.children || {})[childId];
			includedPaths.add(path.join('-'));
			if (node === undefined) return;
			thisLevelNodes.push({
				node,
				path,
				derivedWeight: weightDerivation(node, childId, getDenomWeight(path))
			});
			remainingCount--;
		};
		const selectedOnLastLevel = lastLevelNodes.filter((e) => isPathInTree(e.path, selections));
		if (selectedOnLastLevel.length === 0) {
			break;
		}
		outNodes.push(thisLevelNodes);

		// forced in due to being selected
		for (const possibleParentOfSelected of selectedOnLastLevel) {
			for (const selectedKey of Object.keys(
				getNodeByPath(possibleParentOfSelected.path, selections)?.children || {}
			)) {
				pushFun(possibleParentOfSelected, parseInt(selectedKey));
				if (remainingCount === 0) continue LevelLoop;
			}
		}

		// forced in due to control
		for (const mustInclude of controlSpec.include) {
			for (const lastLevelsNode of selectedOnLastLevel) {
				if (
					Object.hasOwn(lastLevelsNode.node?.children || {}, mustInclude) &&
					!includedPaths.has([...lastLevelsNode.path, mustInclude].join('-'))
				) {
					pushFun(lastLevelsNode, mustInclude);
					if (remainingCount === 0) continue LevelLoop;
				}
			}
		}

		// keeping it as balanced as possible for the remaining
		// plus what remains in an array
		for (const [i, possibleParent] of selectedOnLastLevel.entries()) {
			const numFromThisLevel = Math.round(remainingCount / (selectedOnLastLevel.length - i));
			if (numFromThisLevel === 0) continue;
			const addFromParent: LevelNodeDescription[] = [];
			const denomWeight = getDenomWeight(possibleParent.path);
			for (const [childIdStr, childNode] of Object.entries(possibleParent.node.children || {})) {
				const childId = parseInt(childIdStr);
				if (controlSpec.exclude.includes(childId)) continue;
				const childPath = [...possibleParent.path, childId];
				if (includedPaths.has(childPath.join('-'))) continue;
				const childLevelNodeDesc = {
					node: childNode,
					path: childPath,
					derivedWeight: weightDerivation(childNode, childId, denomWeight)
				};
				if (addFromParent.length < numFromThisLevel) {
					insertKeepingOrder(childLevelNodeDesc, addFromParent, isBetterExtreme);
				} else {
					if (isBetterExtreme(addFromParent[0], childLevelNodeDesc) < 0) {
						addFromParent.shift();
						insertKeepingOrder(childLevelNodeDesc, addFromParent, isBetterExtreme);
					}
				}
			}
			addFromParent.map((v) => thisLevelNodes.push(v));
			remainingCount -= addFromParent.length;
		}
	}
	return outNodes;
}

export function flatFromResp(
	resp: TreeResponse | undefined,
	isSpecialization: boolean,
	spec: TreeSpec
): undefined | tt.LevelT {
	if (resp == undefined) return;
	const globConf: tt.FullControlSpecs = {
		globalSizeBase: isSpecialization ? 'specialization' : 'volume',
		globalLimit: MAX_COUNT_FLAT,
		levelSpecs: [DEFAULT_CONTROL_SPEC]
	};
	const visTree = deriveVisibleTree(resp.tree, globConf, {}, resp.atts, spec);
	if (visTree == undefined) return;
	try {
		const l1Kv = Object.entries(visTree.tree.children || {}).map(
			([k, v]) => [k, { w: v.weight, id: parseInt(k) }] as [string, { w: number; id: number }]
		);
		return Object.fromEntries(l1Kv);
	} catch (error) {
		console.error(error);
	}
}

export function getFlatRescaler(levels: tt.LevelT, nBreakPoints: number, pullerRate: number) {
	let locMaxw: undefined | number = undefined;
	let locMinw: undefined | number = undefined;
	const scaleBpPrep = [];
	for (const { w } of Object.values(levels)) {
		if (locMaxw == undefined || w > locMaxw) locMaxw = w;
		if (locMinw == undefined || w < locMinw) locMinw = w;
		if (nBreakPoints > 0) scaleBpPrep.push(w);
	}
	if (nBreakPoints > 0) scaleBpPrep.sort((a, b) => a - b);
	const newBreakPoints = [locMinw || 0];
	const wspan = (locMaxw || 1) - (locMinw || 0);
	for (let i = 1; i <= nBreakPoints; i++) {
		const rate = i / (nBreakPoints + 1);
		const puller = rate * wspan + (locMinw || 0);
		const qInd = Math.floor(scaleBpPrep.length * rate);
		const qVal = scaleBpPrep[qInd];
		newBreakPoints.push(pullerRate * puller + (1 - pullerRate) * qVal);
	}
	// Equal weights have no span to place them on: each is the heaviest.
	const linScaler = (w: number) => (wspan ? (w - (locMinw || 0)) / wspan : 1);
	return { linScaler, newBreakPoints, locMinw, locMaxw };
}

export function insertKeepingOrder<T>(elem: T, arr: T[], f: (l: T, r: T) => number) {
	//0 if equal, -x if l is 'less desirable'
	let left = 0;
	let right = arr.length - 1;
	let mid: number;
	let compRes: number;

	while (left <= right) {
		mid = Math.floor((left + right) / 2);
		compRes = f(arr[mid], elem);

		if (compRes === 0) {
			return arr.splice(mid, 0, elem);
		} else if (compRes < 0) {
			left = mid + 1;
		} else {
			right = mid - 1;
		}
	}
	arr.splice(left, 0, elem);
}

export function getNodeByPath<S, T extends tt.TreeGen<S>>(
	path: tt.PathInTree,
	root: T | undefined
): T | undefined {
	let lChild = root;
	for (const cid of path) {
		lChild = (lChild?.children || {})[cid] as T | undefined;
		if (lChild === undefined) {
			return lChild;
		}
	}
	return lChild;
}

export function isPathInTree(path: tt.PathInTree, root: tt.BareNode): boolean {
	return getNodeByPath(path, root) != undefined;
}

export function getSomePath(tree: tt.BareNode): tt.PathInTree {
	const path: tt.PathInTree = [];
	for (const [k, v] of Object.entries(tree.children || {})) {
		return [parseInt(k), ...getSomePath(v)];
	}
	return path;
}

export function getChildName(
	path: tt.PathInTree,
	attributeLabels: AttributeLabels,
	treeSpec: TreeSpec
) {
	if (attributeLabels === undefined) {
		return 'Loading...';
	}
	return nameById(attributeLabels, getEntityKind(path, treeSpec), lastE(path));
}

export function nameById(labels: AttributeLabels, atype: string, id: number) {
	const emap = labels[atype];
	if (emap === undefined) {
		return UNKNOWN_NAME;
	}
	return emap[id]?.name || UNKNOWN_NAME;
}

export function getEntityKind(path: tt.PathInTree, treeSpec: TreeSpec) {
	return treeSpec.breakdowns[path.length - 1].attributeType;
}

export const treePathToStr = (path: tt.PathInTree) => path.join('x');

export const pathStrToPath = (pathStr: string) => pathStr.split('x');

function lastE<T>(arr: T[]): T {
	return arr[arr.length - 1];
}
