//! Response segmentation: split model output into scorable chunks.

/// A text segment extracted from a model response.
#[derive(Debug, Clone)]
pub struct Segment {
    pub text: String,
    pub kind: SegmentKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentKind {
    Heading,
    Bullet,
    NumberedItem,
    Paragraph,
    CodeBlock,
}

/// Segment a model response into chunks.
/// Code blocks are identified but excluded from scoring.
pub fn segment(text: &str) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut in_code_block = false;
    let mut code_buf = String::new();
    let mut para_buf = String::new();

    for line in text.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("```") {
            if in_code_block {
                segments.push(Segment {
                    text: code_buf.trim().to_string(),
                    kind: SegmentKind::CodeBlock,
                });
                code_buf.clear();
                in_code_block = false;
            } else {
                flush_para(&mut para_buf, &mut segments);
                in_code_block = true;
            }
            continue;
        }

        if in_code_block {
            code_buf.push_str(line);
            code_buf.push('\n');
            continue;
        }

        if trimmed.is_empty() {
            flush_para(&mut para_buf, &mut segments);
            continue;
        }

        if trimmed.starts_with('#') {
            flush_para(&mut para_buf, &mut segments);
            let text = trimmed.trim_start_matches('#').trim().to_string();
            if !text.is_empty() {
                segments.push(Segment {
                    text,
                    kind: SegmentKind::Heading,
                });
            }
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            flush_para(&mut para_buf, &mut segments);
            let text = trimmed[2..].trim().to_string();
            if !text.is_empty() {
                segments.push(Segment {
                    text,
                    kind: SegmentKind::Bullet,
                });
            }
        } else if trimmed
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
            && trimmed.contains(". ")
        {
            flush_para(&mut para_buf, &mut segments);
            let text = trimmed
                .split_once(". ")
                .map(|x| x.1)
                .unwrap_or("")
                .trim()
                .to_string();
            if !text.is_empty() {
                segments.push(Segment {
                    text,
                    kind: SegmentKind::NumberedItem,
                });
            }
        } else {
            if !para_buf.is_empty() {
                para_buf.push(' ');
            }
            para_buf.push_str(trimmed);
        }
    }

    flush_para(&mut para_buf, &mut segments);

    segments
}

fn flush_para(buf: &mut String, segments: &mut Vec<Segment>) {
    let text = buf.trim().to_string();
    if !text.is_empty() {
        segments.push(Segment {
            text,
            kind: SegmentKind::Paragraph,
        });
    }
    buf.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segment_bullets_and_paragraphs() {
        let text = "Here is my recommendation.\n\n- Use PKCE for public clients\n- Avoid plaintext secrets\n\nThis is a follow-up paragraph.";
        let segs = segment(text);
        assert_eq!(segs.len(), 4);
        assert_eq!(segs[0].kind, SegmentKind::Paragraph);
        assert_eq!(segs[1].kind, SegmentKind::Bullet);
        assert_eq!(segs[2].kind, SegmentKind::Bullet);
        assert_eq!(segs[3].kind, SegmentKind::Paragraph);
    }

    #[test]
    fn test_code_blocks_excluded() {
        let text = "Try this:\n\n```rust\nfn main() {}\n```\n\nThat should work.";
        let segs = segment(text);
        let non_code: Vec<_> = segs.iter().filter(|s| s.kind != SegmentKind::CodeBlock).collect();
        assert_eq!(non_code.len(), 2);
    }
}
