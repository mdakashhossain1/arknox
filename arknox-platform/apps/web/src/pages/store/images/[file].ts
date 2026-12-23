import type { APIRoute, GetStaticPaths } from 'astro';
import { catalog, picture } from '../../../data/store';

// Every picture of a product on sale is copied into the build as /store/images/<pid>.<png|jpg>.
export const getStaticPaths: GetStaticPaths = async () => {
  const paths = [...new Set((await catalog('en')).flatMap((item) => item.images))];
  const found = await Promise.all(paths.map(picture));
  return found.flatMap((item) => (item ? [{ params: { file: item.file }, props: { item } }] : []));
};

export const GET: APIRoute = ({ props }) => {
  const { item } = props as { item: { bytes: ArrayBuffer; type: string } };
  return new Response(item.bytes, { headers: { 'Content-Type': item.type } });
};
