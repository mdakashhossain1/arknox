import type { APIRoute, GetStaticPaths } from 'astro';
import { mediaFiles } from '../../data/content';

// The website's images from the admin, copied into the build so pages load them from this
// site. Their names are the images' public ids, which never change.
export const getStaticPaths = (async () =>
  (await mediaFiles()).map(({ file, type, data }) => ({ params: { file }, props: { type, data } }))) satisfies GetStaticPaths;

export const GET: APIRoute = ({ props }) =>
  new Response(props.data as ArrayBuffer, { headers: { 'Content-Type': props.type as string } });
