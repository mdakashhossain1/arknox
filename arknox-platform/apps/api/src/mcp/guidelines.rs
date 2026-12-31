//! The rules an outside AI tool writes to, served by `content_guidelines`. Limits that the
//! API enforces are repeated here from the same constants, so the two cannot drift apart.

use serde_json::{json, Value};

use crate::{
    content::TAG_LIMIT,
    files::CONTENT_MAX_SIZE,
    rich_text::{self, MAX_LENGTH},
};

#[must_use]
pub fn guidelines() -> Value {
    json!({
        "workflow": [
            "Call content_guidelines first, then list_content to avoid repeating a topic.",
            "Write in English. Add hi or ar only when the owner gave you the text; never machine-translate.",
            "Create a draft with create_draft_post, check it with get_content, and set the SEO fields.",
            "A person publishes after review, unless your token has the publish scope and the owner asked you to.",
        ],
        "post": {
            "slug": "Lowercase English letters, digits and single hyphens, at most 80 characters; leave empty to make it from the title.",
            "title": { "min": 1, "max": 150, "advice": "Plain, specific, the main topic first." },
            "excerpt": { "max": 300, "advice": "One or two sentences that make someone open the post." },
            "body": {
                "format": "HTML limited to the tags below; everything else is removed on save.",
                "tags": rich_text::ALLOWED_TAGS,
                "maxCharacters": MAX_LENGTH,
                "structure": "Start with a short answer to the reader's question, then H2 sections; H3 only inside an H2. No H1: the title is the H1.",
                "links": "Use full https addresses. Outside links are marked nofollow automatically.",
                "blocks": [
                    "[takeaways]", "[note|tip|warning: text]", "[table: caption] with | a | b | rows",
                    "[checklist]", "[faq]...[/faq]", "[cta: /path | title | text | button]",
                    "[image: pid | alt | caption] using a pid from upload_image or list_media",
                ],
                "blockRule": "A block is a paragraph that holds only the block.",
            },
            "seoTitle": { "max": 70, "advice": "Includes the main keyword, reads as a headline, differs from the title when it helps." },
            "seoDescription": { "max": 160, "advice": "One sentence that promises what the post gives; no quotes, no all-caps." },
            "tags": { "max": TAG_LIMIT, "eachMax": 40 },
            "author": "A real person's name; defaults to the token owner.",
        },
        "faq": {
            "question": { "max": 300, "advice": "Phrase it as a visitor would ask it." },
            "answer": { "max": 3000, "advice": "Answer in the first sentence; plain text, no HTML." },
            "visibility": "A new question starts hidden; only a publish token may show it.",
        },
        "images": {
            "types": ["image/png", "image/jpeg"],
            "maxBytes": CONTENT_MAX_SIZE,
            "maxSidePixels": 4000,
            "advice": "Describe every image in its alt text; no text baked into the picture.",
        },
        "quality": [
            "Only facts you can stand behind; no invented statistics, prices, clients or quotes.",
            "Never mention money amounts, customers, orders or private data.",
            "Original wording; no copy of another site.",
            "One topic per post; write for the reader first, search second.",
        ],
        "languages": { "required": "en", "optional": ["hi", "ar"] },
        "errors": "Every failure is a short code such as invalid_request, slug_taken, not_a_draft, scope_required, seo_missing.",
    })
}
