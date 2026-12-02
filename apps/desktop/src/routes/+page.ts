import type { PageLoad } from './$types';
import { pathsFromSearch } from '$lib/paths';

export const load: PageLoad = ({ url }) => ({
  paths: pathsFromSearch(url.search),
});
