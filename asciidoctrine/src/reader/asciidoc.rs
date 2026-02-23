pub use crate::ast::*;
use crate::options::Opts;
use crate::util::{Env, Environment};
use crate::reader::*;
use crate::Result;
use pest::iterators::Pair;
use pest::Parser;

pub struct AsciidocReader {}

impl AsciidocReader {
  pub fn new() -> Self {
    AsciidocReader {}
  }
}

impl crate::Reader for AsciidocReader {
  fn parse<'a>(&self, input: &'a str, args: &Opts, env: &mut Env) -> Result<AST<'a>> {
    let ast = AsciidocParser::parse(Rule::asciidoc, input)?;

    let mut attributes = Vec::new();
    let source = if let Some(path) = &args.input {
      if let Some(path) = path.to_str() {
        attributes.push(Attribute {
          key: "source".to_string(),
          value: AttributeValue::String(path.to_string()),
        });
        Some(path)
      } else {
        None
      }
    } else {
      None
    };

    let mut elements = Vec::new();

    let mut defined = std::collections::HashMap::<String, &'a str>::new();
    let mut header_attributes = input.lines().any(|line| line.starts_with("= "));
    let mut counters = std::collections::HashMap::<&str, usize>::new();
    for element in ast {
      let element = if element.as_rule() == Rule::block {
        element.into_inner().next().unwrap()
      } else {
        element
      };
      let parsed = if element.as_rule() == Rule::conditional_block {
        let directive = element.as_str();
        let mut parts = element.into_inner();
        let name = parts.next().unwrap();
        let body = parts.next().unwrap();
        let active = if directive.starts_with("ifeval::") {
          let expression = name.as_str();
          [">=", "<=", "==", "!=", ">", "<"].iter().copied().find_map(|operator| {
            let (left, right) = expression.split_once(operator)?;
            let left = left.trim().strip_prefix('{')?.strip_suffix('}')?;
            let left: f64 = defined.get(left)?.trim().parse().ok()?;
            let right: f64 = right.trim().parse().ok()?;
            Some(match operator {
              ">=" => left >= right, "<=" => left <= right,
              "==" => left == right, "!=" => left != right,
              ">" => left > right, "<" => left < right, _ => false,
            })
          }).unwrap_or(false)
        } else {
          defined.contains_key(name.as_str()) == directive.starts_with("ifdef::")
        };
        if active {
          let mut paragraph = from_element(&body, Element::Paragraph);
          paragraph.children = parse_paragraph(body.as_str())
            .into_iter().map(|child| child.add_offset(&paragraph)).collect();
          Some(paragraph)
        } else {
          None
        }
      } else {
        process_element(element, source.unwrap_or(""), env)
      };
      if let Some(mut element) = parsed {
        if let Element::Attribute(attribute) = &element.element {
          if element.get_attribute("unset") == Some("true") {
            defined.remove(&attribute.key);
          } else if let AttributeValue::Ref(value) = attribute.value {
            defined.insert(attribute.key.clone(), value);
          }
          if header_attributes {
            attributes.push(attribute.clone());
            continue;
          }
        } else {
          header_attributes = false;
          if matches!(element.element, Element::Title { level: 1 }) {
            if let Some(Attribute { value: AttributeValue::Ref(title), .. }) =
              element.attributes.iter().find(|attribute| attribute.key == "name") {
              defined.insert("doctitle".to_string(), *title);
            }
          }
          for child in &mut element.children {
            if let Some(key) = child.content.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
              let value = if let Some(name) = key.strip_prefix("counter:") {
                let counter = counters.entry(name).or_default();
                *counter += 1;
                Some(AttributeValue::String(counter.to_string()))
              } else {
                defined.get(key).map(|value| AttributeValue::Ref(value))
              };
              if let Some(value) = value {
                child.attributes.push(Attribute { key: "value".to_string(), value });
              }
            }
          }
        }
        elements.push(element);
      }
    }

    Ok(AST {
      content: input,
      elements,
      attributes,
    })
  }
}

#[derive(Parser, Debug, Copy, Clone)]
#[grammar = "reader/asciidoc.pest"]
pub struct AsciidocParser;

fn process_element<'a>(
  element: Pair<'a, asciidoc::Rule>,
  source: &str,
  env: &mut Env,
) -> Option<ElementSpan<'a>> {
  let base = set_span(&element);

  let element = match element.as_rule() {
    Rule::delimited_block => Some(process_delimited_block(element, source, env)),
    Rule::title => Some(process_title(element, base)),
    Rule::header | Rule::title_block => {
      Some(element.into_inner().fold(base, |base, subelement| {
        match subelement.as_rule() {
          Rule::title => process_title(subelement, base.clone()),
          Rule::anchor => process_anchor(subelement, base),
          Rule::attribute_list => process_attribute_list(subelement, base),
          // We just take the attributes at the beginning
          // of the element.
          _ => base,
        }
      }))
    }
    Rule::paragraph => Some(process_paragraph(element)),
    Rule::attribute_entry => {
      let unset = element.as_str().starts_with(":!");
      let mut parts = element.into_inner();
      let key = parts.next()?.as_str().to_string();
      let value = parts.next().map(|p| p.as_str()).unwrap_or("");
      let base = base.element(Element::Attribute(Attribute {
        key,
        value: AttributeValue::Ref(value),
      }));
      Some(if unset { base.add_attribute(Attribute {
        key: "unset".to_string(), value: AttributeValue::Ref("true"),
      }) } else { base })
    },
    Rule::admonition => {
      let mut block = base.element(Element::TypedBlock { kind: BlockType::Example });
      for part in element.into_inner() {
        match part.as_rule() {
          Rule::admonition_type => {
            block = block.add_positional_attribute(AttributeValue::Ref(part.as_str()));
          }
          Rule::line => {
            let mut paragraph = from_element(&part, Element::Paragraph);
            paragraph.children = parse_paragraph(part.as_str())
              .into_iter()
              .map(|child| child.add_offset(&paragraph))
              .collect();
            block.children.push(paragraph);
          }
          _ => {}
        }
      }
      Some(block)
    },
    Rule::list => extract_inner_rule(element, source, env),
    Rule::list_paragraph => Some(process_paragraph(element)),
    Rule::other_list_inline => Some(from_element(&element, Element::Text)),
    Rule::continuation => None,
    Rule::bullet_list => Some(process_children(
      element.clone(),
      set_span(&element).element(Element::List(ListType::Bullet)),
      source,
      env,
    )),
    Rule::numbered_list => Some(process_children(
      element.clone(),
      set_span(&element).element(Element::List(ListType::Number)),
      source,
      env,
    )),
    Rule::labeled_list => {
      let mut list = set_span(&element).element(Element::List(ListType::Bullet));
      for part in element.into_inner() {
        if part.as_rule() == Rule::attribute_list {
          list = process_attribute_list(part, list);
        } else {
          if list.children.is_empty() {
            let first = set_span(&part);
            list.content = &list.content[first.start - list.start..];
            list.start = first.start;
            list.start_line = first.start_line;
            list.start_col = first.start_col;
          }
          if let Some(item) = process_element(part, source, env) {
            list.children.push(item);
          }
        }
      }
      Some(list)
    },
    Rule::labeled_list_element => {
      let mut item = base.element(Element::ListItem(1));
      for part in element.into_inner() {
        match part.as_rule() {
          Rule::label_bullet => item.attributes.push(Attribute {
            key: "term".to_string(),
            value: AttributeValue::Ref(&part.as_str()[..part.as_str().len() - 2]),
          }),
          Rule::labeled_content => {
            let mut paragraph = from_element(&part, Element::Paragraph);
            paragraph.children = parse_paragraph(part.as_str())
              .into_iter().map(|child| child.add_offset(&paragraph)).collect();
            item.children.push(paragraph);
          }
          _ => {}
        }
      }
      Some(item)
    },
    Rule::bullet_list_element | Rule::number_bullet_list_element => {
      let is_bullet = element.as_rule() == Rule::bullet_list_element;
      let mut item = element
        .clone()
        .into_inner()
        .fold(set_span(&element), |base, sub| match sub.as_rule() {
          Rule::bullet | Rule::number_bullet => {
            base.element(Element::ListItem(sub.as_str().trim().len() as u32))
          }
          Rule::list_element => process_children(sub, base, source, env),
          Rule::EOI => base,
          _ => {
            let mut base = base;
            base.children.push(set_span(&sub));
            base
          }
        });
      if is_bullet {
        if let Some(paragraph) = item.children.first_mut() {
          if let Some(rest) = paragraph.content.strip_prefix("[[[") {
            if let Some((anchor, content)) = rest.split_once("]]] ") {
              let skipped = paragraph.content.len() - content.len();
              let anchor = &paragraph.content[3..3 + anchor.len()];
              paragraph.content = content;
              paragraph.start += skipped;
              paragraph.start_col += skipped;
              paragraph.children = vec![paragraph.clone().element(Element::Text)];
              paragraph.children[0].children.clear();
              item.attributes.push(Attribute {
                key: "anchor".to_string(), value: AttributeValue::Ref(anchor),
              });
            }
          }
          let checked = if paragraph.content.starts_with("[*] ") || paragraph.content.starts_with("[x] ") {
            Some("true")
          } else if paragraph.content.starts_with("[ ] ") {
            Some("false")
          } else {
            None
          };
          if let Some(checked) = checked {
            paragraph.content = &paragraph.content[4..];
            paragraph.start += 4;
            paragraph.start_col += 4;
            paragraph.children = parse_paragraph(paragraph.content)
              .into_iter().map(|child| child.add_offset(paragraph)).collect();
            item.attributes.push(Attribute {
              key: "checked".to_string(),
              value: AttributeValue::Ref(checked),
            });
          }
        }
      }
      Some(item)
    },
    Rule::image_block => Some(process_image(element, env)),
    Rule::media_block => {
      let kind = if element.as_str().starts_with("video::") { "video" } else { "audio" };
      let mut media = base.element(Element::ExternalContent).add_attribute(Attribute {
        key: "type".to_string(), value: AttributeValue::Ref(kind),
      });
      for part in element.into_inner() {
        match part.as_rule() {
          Rule::path => media = media.add_attribute(Attribute {
            key: "src".to_string(), value: AttributeValue::Ref(part.as_str()),
          }),
          Rule::inline_attribute_list => media = process_inline_attribute_list(part, media),
          _ => {}
        }
      }
      Some(media)
    },
    Rule::include_macro => Some(process_include(element, source, env)),
    Rule::horizontal_rule | Rule::page_break => Some(base.element(Element::ExternalContent).add_attribute(Attribute {
      key: "kind".to_string(),
      value: AttributeValue::Ref(if element.as_rule() == Rule::page_break { "page-break" } else { "horizontal-rule" }),
    })),
    Rule::block => extract_inner_rule(element, source, env),
    Rule::inline => Some(process_inline(element, base)),
    Rule::EOI => None,
    _ => Some(base),
  };

  element
}

fn process_anchor<'a>(element: Pair<'a, asciidoc::Rule>, base: ElementSpan<'a>) -> ElementSpan<'a> {
  element
    .into_inner()
    .fold(base, |base, element| match element.as_rule() {
      Rule::inline_anchor => process_inline_anchor(element, base),
      _ => base,
    })
}

fn process_inline_anchor<'a>(
  element: Pair<'a, asciidoc::Rule>,
  base: ElementSpan<'a>,
) -> ElementSpan<'a> {
  element.into_inner().fold(base, |base, element| {
    match element.as_rule() {
      Rule::identifier => base.add_attribute(Attribute {
        key: "anchor".to_string(),
        value: AttributeValue::Ref(element.as_str()),
      }),
      // TODO Fehler abfangen und anzeigen
      _ => base,
    }
  })
}

fn process_inline_attribute_list<'a>(
  element: Pair<'a, asciidoc::Rule>,
  base: ElementSpan<'a>,
) -> ElementSpan<'a> {
  element
    .into_inner()
    .fold(base, |base, sub| match sub.as_rule() {
      Rule::attribute => sub
        .into_inner()
        .fold(base, |base, sub| match sub.as_rule() {
          Rule::attribute_value => base.add_positional_attribute(AttributeValue::Ref(sub.as_str())),
          Rule::named_attribute => {
            let mut rules = sub.into_inner();
            let key = rules
              .find_map(|sub| match sub.as_rule() {
                Rule::identifier => Some(sub.as_str()),
                _ => None,
              })
              .unwrap()
              .to_string();
            let value = rules
              .find_map(|sub| match sub.as_rule() {
                Rule::attribute_value => Some(sub.as_str().trim_matches('"').to_string()),
                _ => None,
              })
              .unwrap();

            base.add_attribute(Attribute {
              key: key,
              value: AttributeValue::String(value),
            })
          }
          _ => base.add_child(set_span(&sub)),
        }),
      _ => base.add_child(set_span(&sub)),
    })
}

fn process_attribute_list<'a>(
  element: Pair<'a, asciidoc::Rule>,
  base: ElementSpan<'a>,
) -> ElementSpan<'a> {
  element
    .into_inner()
    .fold(base, |base, sub| match sub.as_rule() {
      Rule::inline_attribute_list => process_inline_attribute_list(sub, base),
      _ => base.add_child(set_span(&sub)),
    })
}

fn process_blocktitle<'a>(
  element: Pair<'a, asciidoc::Rule>,
  base: ElementSpan<'a>,
) -> ElementSpan<'a> {
  element
    .into_inner()
    .fold(base, |base, sub| match sub.as_rule() {
      Rule::line => base.add_attribute(Attribute {
        key: "title".to_string(),
        value: AttributeValue::Ref(sub.as_str()),
      }),
      _ => base.add_child(set_span(&sub)),
    })
}

fn process_delimited_block<'a>(
  element: Pair<'a, asciidoc::Rule>,
  source: &str,
  env: &mut Env,
) -> ElementSpan<'a> {
  let base = set_span(&element);

  element
    .into_inner()
    .fold(base, |base, sub| match sub.as_rule() {
      Rule::anchor => process_anchor(sub, base),
      Rule::attribute_list => process_attribute_list(sub, base),
      Rule::blocktitle => process_blocktitle(sub, base),
      Rule::delimited_table => process_inner_table(sub, base.element(Element::Table), source, env),
      Rule::delimited_comment
      | Rule::delimited_source
      | Rule::delimited_literal
      | Rule::delimited_quote
      | Rule::delimited_sidebar
      | Rule::delimited_open
      | Rule::delimited_passthrough
      | Rule::delimited_example => process_delimited_inner(
        sub.clone(),
        base.element(Element::TypedBlock {
          kind: match sub.as_rule() {
            Rule::delimited_comment => BlockType::Comment,
            Rule::delimited_source | Rule::delimited_literal => BlockType::Listing,
            Rule::delimited_example => BlockType::Example,
            Rule::delimited_quote => BlockType::Quote,
            Rule::delimited_sidebar => BlockType::Sidebar,
            Rule::delimited_open => BlockType::Example,
            Rule::delimited_passthrough => BlockType::Passtrough,
            _ => unreachable!(),
          },
        }),
        source,
        env,
      ),
      _ => base.add_child(set_span(&sub)),
    })
}

fn process_delimited_inner<'a>(
  element: Pair<'a, asciidoc::Rule>,
  base: ElementSpan<'a>,
  source: &str,
  env: &mut Env,
) -> ElementSpan<'a> {
  element.into_inner().fold(base, |base, element| {
    let mut base = base;

    match element.as_rule() {
      Rule::delimited_inner => {
        if let Element::TypedBlock {
          kind: BlockType::Example,
        } = base.element
        {
          let ast = AsciidocParser::parse(Rule::asciidoc, element.as_str()).unwrap();

          let inner_span = set_span(&element);
          for element in ast {
            if let Some(e) = process_element(element, source, env) {
              let mut e = e.add_offset(&inner_span);
              for child in &mut e.children {
                *child = child.clone().add_offset(&inner_span);
              }
              base.children.push(e);
            }
          }
        }
        base.add_attribute(Attribute {
          key: "content".to_string(),
          value: AttributeValue::Ref(element.as_str()),
        })
      }
      _ => base,
    }
  })
}

fn process_title<'a>(element: Pair<'a, asciidoc::Rule>, base: ElementSpan<'a>) -> ElementSpan<'a> {
  match element.as_rule() {
    Rule::title => {
      element.into_inner().fold(base, |base, subelement| {
        match subelement.as_rule() {
          Rule::atx_title_style => base.element(Element::Title {
            level: subelement.as_str().trim().len() as u32,
          }),
          Rule::setext_title_style => base.clone().element(Element::Title {
            level: match subelement.as_str().chars().next().unwrap() {
              '=' => 1,
              '-' => 2,
              '~' => 3,
              '^' => 4,
              _ => {
                return base.error("Unsupported title formatting");
              }
            },
          }),
          Rule::line => base.add_attribute(Attribute {
            key: "name".to_string(),
            value: AttributeValue::Ref(subelement.as_str()),
          }),
          // We just take the attributes at the beginning
          // of the element.
          _ => base.error("Unsupported title formatting"),
        }
      })
    }
    _ => base,
  }
}

fn parse_paragraph<'a>(content: &'a str) -> Vec<ElementSpan<'a>> {
  let mut out = vec![];

  let ast = AsciidocParser::parse(Rule::inline_parser, content).unwrap();

  for element in ast {
    for subelement in element.into_inner() {
      if subelement.as_rule() != Rule::EOI {
        out.push(match subelement.as_rule() {
          Rule::other_inline | Rule::other_list_inline => from_element(&subelement, Element::Text),
          Rule::inline => process_inline(subelement.clone(), set_span(&subelement)),
          _ => set_span(&subelement),
        });
      }
    }
  }

  out
}

fn process_paragraph<'a>(element: Pair<'a, asciidoc::Rule>) -> ElementSpan<'a> {
  let mut base = from_element(&element, Element::Paragraph);

  let mut body = None;
  let mut has_attribute_list = false;
  for subelement in element.clone().into_inner() {
    match subelement.as_rule() {
      Rule::anchor => base = process_anchor(subelement, base),
      Rule::attribute_list => {
        base = process_attribute_list(subelement, base);
        has_attribute_list = true;
      }
      Rule::paragraph_content => {
        let origin = from_element(&subelement, Element::Paragraph);
        body = Some(origin.clone());
        if !has_attribute_list {
          let attributes = base.attributes;
          base = origin;
          base.attributes = attributes;
        }
      }
      _ => (),
    }
  }

  let origin = body.as_ref().unwrap_or(&base);
  base.children = parse_paragraph(origin.content)
    .into_iter()
    .map(|mut child| {
      for nested in &mut child.children {
        *nested = nested.clone().add_offset(origin);
      }
      child.add_offset(origin)
    })
    .collect();

  base
}

fn process_inline<'a>(element: Pair<'a, asciidoc::Rule>, base: ElementSpan<'a>) -> ElementSpan<'a> {
  element
    .into_inner()
    .fold(base, |base, element| match element.as_rule() {
      Rule::monospaced | Rule::strong | Rule::emphasized | Rule::subscript | Rule::superscript | Rule::highlight => {
        let base = base.element(Element::Styled).add_attribute(Attribute {
          key: "style".to_string(),
          value: AttributeValue::Ref(match element.as_rule() {
            Rule::monospaced => "monospaced",
            Rule::strong => "strong",
            Rule::emphasized if element.as_str().starts_with("__") => "emphasized",
            Rule::emphasized => "em",
            Rule::subscript => "subscript",
            Rule::superscript => "superscript",
            Rule::highlight => "mark",
            _ => "not_supported",
          }),
        });

        let base = match concat_elements(element.clone(), Rule::linechar, "") {
          Some(content) => base.add_attribute(Attribute {
            key: "content".to_string(),
            value: AttributeValue::String(content),
          }),
          None => base,
        };
        let mut base = element
          .into_inner()
          .fold(base, |base, subelement| match subelement.as_rule() {
            Rule::inline_anchor => process_inline_anchor(subelement, base),
            _ => base,
          });
        if base.content.starts_with("*_") || base.content.starts_with("_*") ||
          (base.content.starts_with('`') && base.content[1..base.content.len()-1].contains('*')) {
          let inner = &base.content[1..base.content.len()-1];
          let mut origin = base.clone();
          origin.start += 1;
          origin.start_col += 1;
          base.children = parse_paragraph(inner).into_iter().map(|child| child.add_offset(&origin)).collect();
          if base.children.len() == 1 && matches!(base.children[0].element, Element::Styled) {
            if let Some(content) = base.children[0].get_attribute("content") {
              let content = content.to_string();
              if let Some(attribute) = base.attributes.iter_mut().find(|a| a.key == "content") {
                attribute.value = AttributeValue::String(content);
              }
            }
            if let Some(attribute) = base.children[0].attributes.iter_mut().find(|a| a.key == "style" && a.value.as_str() == "em") {
              attribute.value = AttributeValue::Ref("emphasized");
            }
            if let Some(attribute) = base.attributes.iter_mut().find(|a| a.key == "style" && a.value.as_str() == "em") {
              attribute.value = AttributeValue::Ref("emphasized");
            }
          }
        }
        base
      }
      Rule::attribute_reference => base.element(Element::Text),
      Rule::quoted => {
        let raw = element.as_str();
        let (prefix, content) = raw.split_once("]#").unwrap();
        let role = prefix.strip_prefix("[.").unwrap_or(prefix.trim_start_matches('['));
        base.element(Element::Styled)
          .add_attribute(Attribute { key: "style".to_string(), value: AttributeValue::Ref("mark") })
          .add_attribute(Attribute { key: "content".to_string(), value: AttributeValue::String(content.trim_end_matches('#').to_string()) })
          .add_attribute(Attribute { key: "role".to_string(), value: AttributeValue::Ref(role) })
      }
      Rule::inline_passthrough => {
        let fence = if element.as_str().starts_with("+++") { 3 } else { 2 };
        let content = &element.as_str()[fence..element.as_str().len() - fence];
        base.element(Element::Styled)
          .add_attribute(Attribute { key: "style".to_string(), value: AttributeValue::Ref("passthrough") })
          .add_attribute(Attribute { key: "content".to_string(), value: AttributeValue::Ref(content) })
      },
      Rule::keyboard_macro => {
        let kind = if element.as_str().starts_with("btn:") { "btn" } else { "kbd" };
        element.into_inner().fold(
        base.element(Element::ExternalContent).add_attribute(Attribute {
          key: "type".to_string(), value: AttributeValue::Ref(kind),
        }),
        |base, part| match part.as_rule() {
          Rule::inline_attribute_list => process_inline_attribute_list(part, base),
          _ => base,
        },
      )
      },
      Rule::icon_macro => element.into_inner().fold(
        base.element(Element::ExternalContent).add_attribute(Attribute {
          key: "type".to_string(), value: AttributeValue::Ref("icon"),
        }), |base, part| match part.as_rule() {
          Rule::identifier => base.add_attribute(Attribute {
            key: "name".to_string(), value: AttributeValue::Ref(part.as_str()),
          }),
          Rule::inline_attribute_list => process_inline_attribute_list(part, base),
          _ => base,
        },
      ),
      Rule::menu_macro => element.into_inner().fold(
        base.element(Element::ExternalContent).add_attribute(Attribute {
          key: "type".to_string(), value: AttributeValue::Ref("menu"),
        }), |base, part| match part.as_rule() {
          Rule::identifier => base.add_attribute(Attribute {
            key: "target".to_string(), value: AttributeValue::Ref(part.as_str()),
          }),
          Rule::inline_attribute_list => process_inline_attribute_list(part, base),
          _ => base,
        },
      ),
      Rule::hard_break => from_element(&element.into_inner().next().unwrap(), Element::ExternalContent)
        .add_attribute(Attribute {
          key: "kind".to_string(),
          value: AttributeValue::Ref("line-break"),
        }),
      Rule::replacement => base.element(Element::Styled)
        .add_attribute(Attribute {
          key: "style".to_string(),
          value: AttributeValue::Ref("replacement"),
        })
        .add_attribute(Attribute {
          key: "content".to_string(),
          value: AttributeValue::String(match element.as_str() {
            "(C)" => "©",
            "(TM)" => "™",
            "->" => "→",
            "<-" => "←",
            "..." => "…",
            "--" => "—",
            _ => unreachable!(),
          }.to_string()),
        }),
      Rule::inline_image => element.into_inner().fold(base.element(Element::Image), |base, part| match part.as_rule() {
        Rule::path => base.add_attribute(Attribute {
          key: "src".to_string(),
          value: AttributeValue::Ref(part.as_str()),
        }),
        Rule::inline_attribute_list => process_inline_attribute_list(part, base),
        _ => base,
      }),
      Rule::link => process_link(element, base),
      Rule::xref => process_xref(element, base),
      Rule::footnote | Rule::footnoteref => process_footnote(element, base),
      _ => base,
    })
}

fn process_link<'a>(element: Pair<'a, asciidoc::Rule>, base: ElementSpan<'a>) -> ElementSpan<'a> {
  element
    .into_inner()
    .fold(base.element(Element::Link), |base, element| {
      match element.as_rule() {
        Rule::url => {
          let base = base.add_attribute(Attribute {
            key: "url".to_string(),
            value: AttributeValue::Ref(element.as_str()),
          });
          let element = element.into_inner().next().unwrap(); // TODO Fehler möglich?
          base.add_attribute(Attribute {
            key: "protocol".to_string(),
            value: AttributeValue::Ref(element.as_str()),
          })
        }
        Rule::inline_attribute_list => process_inline_attribute_list(element, base),
        _ => base.add_child(set_span(&element)),
      }
    })
}

fn process_xref<'a>(element: Pair<'a, asciidoc::Rule>, base: ElementSpan<'a>) -> ElementSpan<'a> {
  let base = element
    .clone()
    .into_inner()
    .fold(base.element(Element::XRef), |base, element| {
      match element.as_rule() {
        Rule::xref_target => base.add_attribute(Attribute {
          key: "id".to_string(),
          value: AttributeValue::Ref(element.as_str()),
        }),
        Rule::word => base,
        _ => base,
      }
    });

  if base.get_attribute("id").is_some_and(|id| id.contains('#') || id.contains('/')) {
    if let Some((_, label)) = element.as_str().strip_suffix(">>").and_then(|s| s.split_once(',')) {
      return base.add_positional_attribute(AttributeValue::Ref(label.trim()));
    }
    base
  } else {
    match concat_elements(element, Rule::word, " ") {
      Some(content) => base.add_attribute(Attribute {
        key: "content".to_string(),
        value: AttributeValue::String(content),
      }),
      None => base,
    }
  }
}

fn process_footnote<'a>(element: Pair<'a, asciidoc::Rule>, base: ElementSpan<'a>) -> ElementSpan<'a> {
  let reference = element.as_rule() == Rule::footnoteref;
  let mut base = base.element(Element::Footnote);
  if let Some(list) = element.into_inner().next() {
    let contents = list.as_str().strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap_or("");
    if reference {
      let (id, content) = contents.split_once(',').unwrap_or((contents, ""));
      base = base.add_attribute(Attribute { key: "id".to_string(), value: AttributeValue::Ref(id) });
      if !content.is_empty() {
        base = base.add_attribute(Attribute { key: "content".to_string(), value: AttributeValue::Ref(content) });
      }
    } else {
      base = base.add_attribute(Attribute { key: "content".to_string(), value: AttributeValue::Ref(contents) });
    }
  }
  base
}

fn process_image<'a>(element: Pair<'a, asciidoc::Rule>, env: &mut Env) -> ElementSpan<'a> {
  let base = element.clone().into_inner().flatten().fold(
    set_span(&element).element(Element::Image),
    |base, element| match element.as_rule() {
      Rule::url => base.add_attribute(Attribute {
        key: "path".to_string(),
        value: AttributeValue::Ref(element.as_str()),
      }),
      Rule::path => base.add_attribute(Attribute {
        key: "path".to_string(),
        value: AttributeValue::Ref(element.as_str()),
      }),
      Rule::inline_attribute_list => process_inline_attribute_list(element, base),
      _ => base,
    },
  );

  match base.get_attribute("opts") {
    Some("inline") => match base.get_attribute("path") {
      Some(path) => match env.read_to_string(path) {
        Ok(content) => base.add_attribute(Attribute {
          key: "content".to_string(),
          value: AttributeValue::String(content),
        }),
        Err(e) => base.clone().error(&format!(
          "couldn't read content of image file {} ({})",
          path, e
        )),
      },
      None => base.error("There was no path of inline image defined"),
    },
    Some(_) | None => base,
  }
}

#[derive(Debug, PartialEq)]
enum ColKind {
  Default,
  Asciidoc,
}

#[derive(Debug, PartialEq)]
struct ColumnFormat {
  length: usize,
  kind: ColKind,
}

fn parse_column_format(input: &str) -> ColumnFormat {
  ColumnFormat {
    length: 1,
    kind: match input {
      "a" => ColKind::Asciidoc,
      _ => ColKind::Default,
    },
  }
}

fn parse_columns_format(input: &str) -> Vec<ColumnFormat> {
  input
    .split(',')
    .map(|input| parse_column_format(input.trim()))
    .collect()
}

fn parse_columns_format_from_content(input: &str, delimiter: char) -> Vec<ColumnFormat> {
  input
    .lines()
    .next()
    .unwrap_or("")
    .matches(delimiter)
    .map(|_| ColumnFormat {
      length: 1,
      kind: ColKind::Default,
    })
    .collect()
}

fn process_inner_table<'a>(
  element: Pair<'a, asciidoc::Rule>,
  mut base: ElementSpan<'a>,
  source: &str,
  env: &mut Env,
) -> ElementSpan<'a> {
  // Extract the delimiter character from the opening fence (first character)
  let delimiter = base
    .get_attribute("separator")
    .unwrap_or_else(|| element.as_str())
    .chars()
    .next()
    .unwrap_or('|');

  let content = element
    .into_inner()
    .find(|sub| sub.as_rule() == Rule::delimited_inner)
    .unwrap()
    .as_str();

  let col_format = match base.get_attribute("cols") {
    Some(fmt) => parse_columns_format(fmt),
    None => parse_columns_format_from_content(content, delimiter),
  };

  base.children = if base.get_attribute("format") == Some("csv") {
    content.lines().filter(|line| !line.is_empty()).map(|line| ElementSpan {
      element: Element::TableRow, source: None, content: "", start: 0, end: 0,
      start_line: 0, start_col: 0, end_line: 0, end_col: 0,
      children: line.split(',').map(|part| process_table_cell(part.trim(), &ColumnFormat { length: 1, kind: ColKind::Default }, source, env)).collect(),
      positional_attributes: vec![], attributes: vec![],
    }).collect()
  } else {
    process_table_content(content, col_format, delimiter, source, env)
  };
  if let Some(cols) = base.get_attribute("cols") {
    let alignments: Vec<_> = cols.split(',').map(|col| match col.trim() {
      "<" => Some("left"), "^" => Some("center"), ">" => Some("right"), _ => None,
    }).collect();
    for row in &mut base.children {
      for (index, cell) in row.children.iter_mut().enumerate() {
        if let Some(Some(alignment)) = alignments.get(index) {
          cell.attributes.push(Attribute { key: "halign".to_string(), value: AttributeValue::Ref(alignment) });
        }
      }
    }
  }
  let content_offset = content.as_ptr() as usize - base.content.as_ptr() as usize;
  let content_start = base.start + content_offset;
  let content_line = base.start_line + base.content[..content_offset].bytes().filter(|&b| b == b'\n').count();
  let mut cursor = 0;
  let header = base.get_attribute("options").is_some_and(|options| options.split(',').any(|option| option.trim() == "header"));
  let csv = base.get_attribute("format") == Some("csv");
  for (index, row) in base.children.iter_mut().enumerate() {
    let mut row_start = None;
    let mut row_end = 0;
    for cell in &mut row.children {
      if let Some(found) = content[cursor..].find(cell.content) {
        let local = cursor + found;
        let absolute = content_start + local;
        let line = content_line + content[..local].bytes().filter(|&b| b == b'\n').count();
        let col = local - content[..local].rfind('\n').map_or(0, |pos| pos + 1) + 1;
        cell.start = absolute;
        cell.end = absolute + cell.content.len();
        cell.start_line = line;
        cell.end_line = line + cell.content.bytes().filter(|&b| b == b'\n').count();
        cell.start_col = col;
        cell.end_col = col + cell.content.len();
        if let Some(paragraph) = cell.children.first_mut() {
          paragraph.start = cell.start;
          paragraph.end = cell.end;
          paragraph.start_line = cell.start_line;
          paragraph.end_line = cell.end_line;
          paragraph.start_col = cell.start_col;
          paragraph.end_col = cell.end_col;
          paragraph.children = if cell.attributes.iter().any(|attribute| attribute.key == "style") {
            vec![paragraph.clone().element(Element::Text)]
          } else {
            parse_paragraph(paragraph.content)
              .into_iter().map(|child| child.add_offset(paragraph)).collect()
          };
          if let Some(text) = paragraph.children.first_mut() {
            text.children.clear();
          }
        }
        row_start.get_or_insert(if csv { local } else { local.saturating_sub(1) });
        row_end = local + cell.content.len();
        cursor = row_end;
      }
    }
    if let Some(start) = row_start {
      let start = content[..start].rfind('\n').map_or(0, |pos| pos + 1);
      row.content = &content[start..row_end];
      row.start = content_start + start;
      row.end = content_start + row_end;
      row.start_line = content_line + content[..start].bytes().filter(|&b| b == b'\n').count();
      row.end_line = content_line + content[..row_end].bytes().filter(|&b| b == b'\n').count();
      row.start_col = 1;
      row.end_col = row_end - content[..row_end].rfind('\n').map_or(0, |pos| pos + 1) + 1;
    }
    if header && index == 0 {
      row.attributes.push(Attribute { key: "section".to_string(), value: AttributeValue::Ref("head") });
    }
  }
  base
}

fn process_table_content<'a>(
  input: &'a str,
  col_format: Vec<ColumnFormat>,
  delimiter: char,
  source: &str,
  env: &mut Env,
) -> Vec<ElementSpan<'a>> {
  if input.contains("|a|") || input.contains("|e|") || input.contains("|h|") || input.contains("|m|") || input.contains("|s|") {
    let mut rows = Vec::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
      let mut row = ElementSpan {
        element: Element::TableRow, source: None, content: "", start: 0, end: 0,
        start_line: 0, start_col: 0, end_line: 0, end_col: 0,
        children: vec![], positional_attributes: vec![], attributes: vec![],
      };
      let mut style = None;
      for part in line.split(delimiter).skip(1) {
        let part = part.trim();
        if let Some(kind) = match part {
          "a" => Some("asciidoc"), "e" => Some("emphasis"), "h" => Some("header"),
          "m" => Some("monospace"), "s" => Some("strong"), _ => None,
        } {
          style = Some(kind);
          continue;
        }
        let mut cell = process_table_cell(part, &ColumnFormat { length: 1, kind: ColKind::Default }, source, env);
        if let Some(kind) = style.take() {
          cell.attributes.push(Attribute { key: "style".to_string(), value: AttributeValue::Ref(kind) });
        }
        row.children.push(cell);
      }
      rows.push(row);
    }
    return rows;
  }
  if input.contains("+|") {
    let mut rows = Vec::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
      let mut row = ElementSpan {
        element: Element::TableRow, source: None, content: "", start: 0, end: 0,
        start_line: 0, start_col: 0, end_line: 0, end_col: 0,
        children: vec![], positional_attributes: vec![], attributes: vec![],
      };
      let parts: Vec<&str> = line.split(delimiter).skip(1).collect();
      for (index, part) in parts.iter().enumerate() {
        let mut part = part.trim();
        let mut span = None;
        if index > 0 {
          if let Some(count) = parts[index - 1].trim().split_whitespace().last().and_then(|word| word.strip_suffix('+')) {
            if count.chars().all(|c| c.is_ascii_digit()) {
              span = Some(("colspan", count));
            }
          }
        }
        if let Some((prefix, count)) = part.rsplit_once(' ') {
          if count.strip_suffix('+').is_some_and(|n| n.chars().all(|c| c.is_ascii_digit())) {
            part = prefix;
          }
        }
        if let Some(prefix) = part.strip_prefix(|c: char| c.is_ascii_digit()) {
          if part.contains('+') {
            let digit = &part[..part.len() - prefix.len()];
            span = Some(("colspan", digit));
            part = prefix.trim_start_matches('+').trim();
          }
        }
        let mut cell = process_table_cell(part, &ColumnFormat { length: 1, kind: ColKind::Default }, source, env);
        if let Some((key, value)) = span {
          cell.attributes.push(Attribute { key: key.to_string(), value: AttributeValue::Ref(value) });
        }
        row.children.push(cell);
      }
      if let Some(prefix) = line.strip_prefix('.') {
        if let Some((count, _)) = prefix.split_once("+|") {
          if let Some(cell) = row.children.first_mut() {
            cell.attributes.push(Attribute { key: "rowspan".to_string(), value: AttributeValue::Ref(count) });
          }
        }
      }
      rows.push(row);
    }
    return rows;
  }
  let mut cells = vec![];
  let mut cell_start: Option<usize> = None;
  let mut current_pos = 0;

  for line in input.lines() {
    let line_start = current_pos;
    let line_len = line.len();
    let trimmed = line.trim_start();
    let trimmed_offset = line.len() - trimmed.len();

    // Check if this line starts with the cell delimiter
    if trimmed.starts_with(delimiter) {
      // Save any previous cell
      if let Some(start) = cell_start {
        let content = input[start..current_pos].trim();
        let fmt = &col_format[cells.len() % col_format.len()];

        cells.push(process_table_cell(content, fmt, source, env));
        cell_start = None;
      }

      // Check if there are multiple delimiters on this line
      let rest_of_line = &trimmed[delimiter.len_utf8()..];
      if rest_of_line.contains(delimiter) {
        // Multiple cells on this line - split them
        let line_offset = line_start + trimmed_offset + delimiter.len_utf8();
        let parts: Vec<&str> = rest_of_line.split(delimiter).collect();

        // Process all but the last part as complete cells
        let mut char_offset = 0;
        for (i, part) in parts.iter().enumerate() {
          if i < parts.len() - 1 {
            // Complete cell
            let fmt = &col_format[cells.len() % col_format.len()];
            cells.push(process_table_cell(part.trim(), fmt, source, env));
            char_offset += part.len() + delimiter.len_utf8();
          } else {
            // Last part might continue on next lines
            if !part.trim().is_empty() || i == parts.len() - 1 {
              cell_start = Some(line_offset + char_offset);
            }
          }
        }
      } else {
        // Single cell starting on this line
        cell_start = Some(line_start + trimmed_offset + delimiter.len_utf8());
      }
    } else if cell_start.is_none() && !trimmed.is_empty() {
      // If this is the first content and no delimiter seen, it's an implicit first cell
      cell_start = Some(line_start);
    }

    current_pos += line_len + 1; // +1 for newline
  }

  // Don't forget the last cell
  if let Some(start) = cell_start {
    let content = input[start..].trim();
    let fmt = &col_format[cells.len() % col_format.len()];

    if content.starts_with("|===") || content.starts_with("!===") {
      if let Ok(ast) = AsciidocParser::parse(Rule::delimited_table, content) {
        for element in ast {
          let base = set_span(&element).element(Element::Table);
          cells.push(process_inner_table(element, base, source, env));
        }
      }
    } else {
      cells.push(process_table_cell(content, fmt, source, env));
    }
  }

  // Group cells into rows
  let mut rows = vec![];
  let len = col_format.len();
  for chunk in cells.chunks(len) {
    rows.push(ElementSpan {
      element: Element::TableRow,
      source: None,
      content: "",
      start: 0,
      end: 0,
      start_line: 0,
      start_col: 0,
      end_line: 0,
      end_col: 0,
      children: chunk.to_vec(),
      positional_attributes: vec![],
      attributes: vec![],
    })
  }

  rows
}

fn process_table_cell<'a>(
  content: &'a str,
  fmt: &ColumnFormat,
  source: &str,
  env: &mut Env,
) -> ElementSpan<'a> {
  let mut base = ElementSpan {
    element: Element::TableCell,
    source: None,
    content,
    start: 0,
    end: 0,
    start_line: 0,
    start_col: 0,
    end_line: 0,
    end_col: 0,
    children: vec![],
    positional_attributes: vec![],
    attributes: vec![],
  };

  base.children = match fmt.kind {
    ColKind::Asciidoc => {
      let ast = AsciidocParser::parse(Rule::asciidoc, content).unwrap();

      let mut elements = vec![];

      for element in ast {
        if let Some(element) = process_element(element, source, env) {
          elements.push(element);
        }
      }
      elements
    }
    ColKind::Default => {
      let mut base = base.clone();
      base.element = Element::Paragraph;
      base.children = parse_paragraph(content);

      vec![base]
    }
  };

  base
}

fn process_include<'a>(
  element: Pair<'a, asciidoc::Rule>,
  source: &str,
  env: &mut Env,
) -> ElementSpan<'a> {
  let base = set_span(&element);

  let base = element
    .clone()
    .into_inner()
    .flatten()
    .fold(base, |base, element| match element.as_rule() {
      Rule::inline_anchor => process_inline_anchor(element, base),
      Rule::path => base.add_attribute(Attribute {
        key: "path".to_string(),
        value: AttributeValue::Ref(element.as_str()),
      }),
      Rule::inline_attribute_list => process_inline_attribute_list(element, base),
      _ => base,
    });

  let mut base = base;
  for named in element.clone().into_inner().flatten().flat_map(|part| part.into_inner()) {
    if named.as_rule() == Rule::named_attribute {
      let mut parts = named.into_inner();
      if let (Some(key), Some(value)) = (parts.next(), parts.next()) {
        if let Some(attribute) = base.attributes.iter_mut().find(|a| a.key == key.as_str()) {
          attribute.value = AttributeValue::Ref(value.as_str());
        }
      }
    }
  }
  let path = match base.get_attribute("path") {
    Some(path) => path,
    None => {
      return base.error("include macro without path");
    }
  };
  // Resolve the path relative to the current source file
  let path = {
    use std::path::Path;
    if let Some(parent) = Path::new(source).parent() {
      if let Some(parent_str) = parent.to_str() {
        if !parent_str.is_empty() {
          format!("{}/{}", parent_str, path)
        } else {
          path.to_string()
        }
      } else {
        path.to_string()
      }
    } else {
      path.to_string()
    }
  };

  let content = match env.read_to_string(&path) {
    Ok(content) => content,
    Err(e) => {
      if matches!(&e, crate::AsciidoctrineError::Io(io) if io.kind() == std::io::ErrorKind::NotFound) {
        return base.error("File not found");
      }
      return base.error(&format!("couldn't read included file {} ({})", path, e));
    }
  };

  let lines = base.get_attribute("lines").and_then(|range| {
    let (start, end) = range.split_once("..")?;
    Some((start.parse::<usize>().ok()?, end.parse::<usize>().ok()?))
  });
  let tag = base.get_attribute("tag").map(str::to_string);
  let anchored = base.get_attribute("anchor").is_some();
  let leveloffset = base.get_attribute("leveloffset").and_then(|value| value.parse::<i32>().ok());
  let include_el =
    match IncludeElement::from_parser(
      content,
      env,
      &|content_ref, env| {
        let selected = if let Some((start, end)) = lines {
          let from = content_ref.split_inclusive('\n').take(start.saturating_sub(1)).map(str::len).sum::<usize>();
          let len = content_ref[from..].split_inclusive('\n').take(end.saturating_sub(start) + 1).map(str::len).sum::<usize>();
          &content_ref[from..from + len]
        } else if let Some(tag) = &tag {
          let open = format!("// tag::{}[]\n", tag);
          let close = format!("// end::{}[]", tag);
          match (content_ref.find(&open), content_ref.find(&close)) {
            (Some(start), Some(end)) if start + open.len() <= end => &content_ref[start + open.len()..end],
            _ => content_ref,
          }
        } else {
          content_ref
        };
        match AsciidocParser::parse(Rule::asciidoc, selected) {
        Ok(ast) => {
          let mut elements = Vec::new();
          for element in ast {
            if let Some(mut element) = process_element(element, &path, env) {
              if lines.is_some() || tag.is_some() || leveloffset.is_some() || anchored || !source.is_empty() || selected.contains("include::") {
                element.source = Some(path.to_string());
              }
              if let (Some(offset), Element::Title { level }) = (leveloffset, &mut element.element) {
                if let Some(adjusted) = level.checked_add_signed(offset) {
                  *level = adjusted;
                }
              }
              elements.push(element);
            }
          }
          Ok(AST {
            content: selected,
            elements,
            attributes: vec![Attribute {
              key: "source".to_string(),
              value: AttributeValue::String(path.to_string()),
            }],
          })
        }
        Err(e) => Err(format!("couldn't parse included file {} ({})", path, e)),
        }
      },
    ) {
      Ok(inner_ast) => inner_ast,
      Err(e) => {
        return base
          .clone()
          .error(&format!("couldn't parse included file {} ({})", path, e));
      }
    };

  base.element(Element::IncludeElement(include_el))
}

// Helper functions

fn concat_elements<'a>(
  element: Pair<'a, asciidoc::Rule>,
  filter: asciidoc::Rule,
  join: &str,
) -> Option<String> {
  let elements: Vec<_> = element
    .into_inner()
    .filter(|e| e.as_rule() == filter)
    .map(|e| e.as_str())
    .collect();

  if elements.len() > 0 {
    Some(elements.join(join))
  } else {
    None
  }
}

fn process_children<'a>(
  element: Pair<'a, asciidoc::Rule>,
  base: ElementSpan<'a>,
  source: &str,
  env: &mut Env,
) -> ElementSpan<'a> {
  let mut base = base;

  base.children = element
    .into_inner()
    .filter_map(|sub| process_element(sub, source, env))
    .collect();

  base
}

fn extract_inner_rule<'a>(
  element: Pair<'a, asciidoc::Rule>,
  source: &str,
  env: &mut Env,
) -> Option<ElementSpan<'a>> {
  let base = set_span(&element);
  match element.into_inner().next() {
    Some(element) => process_element(element, source, env),
    None => Some(base.error("must have a subfield in the parser but nothing is found")),
  }
}

fn set_span<'a>(element: &Pair<'a, asciidoc::Rule>) -> ElementSpan<'a> {
  from_element(
    element,
    Element::Error(format!("Not implemented:{:?}", element)),
  )
}

fn from_element<'a>(rule: &Pair<'a, asciidoc::Rule>, element: Element<'a>) -> ElementSpan<'a> {
  let (start_line, start_col) = rule.as_span().start_pos().line_col();
  let (end_line, end_col) = rule.as_span().end_pos().line_col();

  ElementSpan {
    element,
    source: None, // TODO
    content: rule.as_str(),
    children: Vec::new(),
    attributes: Vec::new(),
    positional_attributes: Vec::new(),
    start: rule.as_span().start(),
    end: rule.as_span().end(),
    start_line,
    start_col,
    end_line,
    end_col,
  }
}
