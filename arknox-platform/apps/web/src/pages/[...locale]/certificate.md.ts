import type { APIRoute } from 'astro';
import { pageDoc } from '../../data/pageDocs';
import { localePaths } from '../../i18n';

export const getStaticPaths = localePaths;

export const GET: APIRoute = ({ params }) => new Response(pageDoc('certificate', params.locale ?? 'en'), { headers: { 'Content-Type': 'text/markdown; charset=utf-8' } });
