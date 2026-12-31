import assert from 'node:assert/strict';
import { test } from 'node:test';
import { imageIds, renderPost, slugOf, type RenderOptions } from './postBody.ts';

const labels = { note: 'Note', tip: 'Tip', warning: 'Warning', takeaways: 'Key takeaways', transcript: 'Transcript', watchOnYoutube: 'Watch on YouTube', anchor: 'Link', chartData: 'Chart data', ctaButton: 'Learn more', copy: 'Copy', copied: 'Copied' };
const options: RenderOptions = { lang: 'en', dir: 'ltr', labels, origin: 'https://arknox.in/', localize: (path) => path, image: () => undefined };

test('headings get anchors and appear in the contents list', () => {
  const out = renderPost('<h2>Plan it</h2><p>Text</p><h3>Budget</h3><p>More</p>', options);
  assert.deepEqual(out.headings.map((item) => item.id), ['plan-it', 'budget']);
  assert.match(out.html, /<h2 id="plan-it">Plan it<a class="heading-anchor" href="#plan-it"/);
  assert.match(out.markdown, /^## Plan it/);
});

test('links: own pages become relative, editorial links follow, marked links do not', () => {
  const out = renderPost('<p><a href="https://arknox.in/services" rel="noopener noreferrer nofollow">a</a> <a href="https://example.org/x" rel="nofollow">b</a> <a href="https://example.org/y#sponsored">c</a></p>', options);
  assert.match(out.html, /<a href="\/services">a<\/a>/);
  assert.match(out.html, /<a href="https:\/\/example.org\/x" rel="noopener noreferrer">b<\/a>/);
  assert.match(out.html, /href="https:\/\/example.org\/y" rel="sponsored nofollow noopener noreferrer"/);
});

test('shortcodes: table, callout, chart, faq, video', () => {
  const body = '<p>[table: Plans]</p><p>| Plan | Cost |<br>| --- | --- |<br>| A | Low |</p><p>[tip: Use a brief.]</p><p>[chart: Effort | A=2, B=6 | days]</p><h2>FAQ</h2><p>[faq]</p><h3>Q one?</h3><p>Answer one.</p><p>[/faq]</p><p>[youtube: dQw4w9WgXcQ | A video | Words spoken | 2020-01-02]</p>';
  const out = renderPost(body, options);
  assert.match(out.html, /<caption>Plans<\/caption>/);
  assert.match(out.html, /<th scope="col">Plan<\/th>/);
  assert.match(out.html, /callout callout-tip/);
  assert.match(out.html, /<svg viewBox="0 0 640 104" role="img"/);
  assert.deepEqual(out.questions, [{ question: 'Q one?', answer: 'Answer one.' }]);
  assert.equal(out.videos[0].uploadDate, '2020-01-02');
  assert.match(out.html, /youtube-nocookie\.com\/embed\/dQw4w9WgXcQ/);
  assert.match(out.markdown, /\| A \| Low \|/);
});

test('text that is not a shortcode stays as written and ids are unique', () => {
  const out = renderPost('<p>[1] a footnote</p><h2>Same</h2><h2>Same</h2>', options);
  assert.match(out.html, /<p>\[1\] a footnote<\/p>/);
  assert.deepEqual(out.headings.map((item) => item.id), ['same', 'same-2']);
  assert.equal(slugOf('एक शीर्षक'), 'एक-शीर्षक');
  assert.deepEqual(imageIds('<p>[image: 2f1d7c9e-1111-4222-8333-444455556666 | a | b]</p>'), ['2f1d7c9e-1111-4222-8333-444455556666']);
});
