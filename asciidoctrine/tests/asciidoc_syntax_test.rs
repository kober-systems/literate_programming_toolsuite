use anyhow::Result;
use asciidoctrine::reader::asciidoc::AsciidocReader;
use asciidoctrine::util::Environment;
use asciidoctrine::{self, *};
use clap::Parser;
use pretty_assertions::assert_eq;

#[test]
fn parse_empty_document() -> Result<()> {
  let ast = AST {
    content: "",
    elements: Vec::new(),
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse("", &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_whitespace_only() -> Result<()> {
  let ast = AST {
    content: "  ",
    elements: Vec::new(),
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse("  ", &opts, &mut env)?);
  Ok(())
}

// --------------------------------------------------------------------------
// Headers
// --------------------------------------------------------------------------

#[test]
fn parse_basic_header() -> Result<()> {
  let ast = AST {
    content: "= test\n",
    elements: vec![ElementSpan {
      source: None,
      content: "= test",
      element: Element::Title { level: 1 },
      start: 0,
      end: 6,
      start_line: 1,
      start_col: 1,
      end_line: 1,
      end_col: 7,
      children: Vec::new(),
      positional_attributes: Vec::new(),
      attributes: vec![Attribute {
        key: "name".to_string(),
        value: AttributeValue::Ref("test"),
      }],
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  //assert_eq!(ast, asciidoc::parse_ast("= test")); // TODO
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse("= test\n", &opts, &mut env)?);

  // TODO author_info, attributes, etc
  Ok(())
}

#[test]
fn parse_title_with_anchor() -> Result<()> {
  let ast = AST {
    content: "[[test-anchor]]\n== test\n",
    elements: vec![ElementSpan {
      source: None,
      content: "[[test-anchor]]\n== test",
      element: Element::Title { level: 2 },
      start: 0,
      end: 23,
      start_line: 1,
      start_col: 1,
      end_line: 2,
      end_col: 8,
      children: Vec::new(),
      positional_attributes: Vec::new(),
      attributes: vec![
        Attribute {
          key: "anchor".to_string(),
          value: AttributeValue::Ref("test-anchor"),
        },
        Attribute {
          key: "name".to_string(),
          value: AttributeValue::Ref("test"),
        },
      ],
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(
    ast,
    reader.parse("[[test-anchor]]\n== test\n", &opts, &mut env)?
  );
  Ok(())
}

#[test]
fn parse_atx_header() -> Result<()> {
  let ast = AST {
    content: "== test\n",
    elements: vec![ElementSpan {
      source: None,
      content: "== test",
      element: Element::Title { level: 2 },
      start: 0,
      end: 7,
      start_line: 1,
      start_col: 1,
      end_line: 1,
      end_col: 8,
      children: Vec::new(),
      positional_attributes: Vec::new(),
      attributes: vec![Attribute {
        key: "name".to_string(),
        value: AttributeValue::Ref("test"),
      }],
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse("== test\n", &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_setext_header() -> Result<()> {
  let ast = AST {
    content: "test\n====\n",
    elements: vec![ElementSpan {
      source: None,
      content: "test\n====",
      element: Element::Title { level: 1 },
      start: 0,
      end: 9,
      start_line: 1,
      start_col: 1,
      end_line: 2,
      end_col: 5,
      children: Vec::new(),
      positional_attributes: Vec::new(),
      attributes: vec![Attribute {
        key: "name".to_string(),
        value: AttributeValue::Ref("test"),
      }],
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse("test\n====\n", &opts, &mut env)?);

  // TODO Andere Titel
  Ok(())
}

// --------------------------------------------------------------------------
// Delimited blocks
// --------------------------------------------------------------------------

#[test]
fn parse_code() -> Result<()> {
  let input = r#"
[source, lua]
.this is a test snippet
----------------------------------------
require "mytestmodule"

----------------------------------------
"#;

  let code = r#"require "mytestmodule"
"#;

  let ast = AST {
    content: input,
    elements: vec![ElementSpan {
      source: None,
      content: input.trim(),
      element: Element::TypedBlock {
        kind: BlockType::Listing,
      },
      start: 1,
      end: 144,
      start_line: 2,
      start_col: 1,
      end_line: 7,
      end_col: 41,
      children: Vec::new(),
      positional_attributes: vec![AttributeValue::Ref("source"), AttributeValue::Ref("lua")],
      attributes: vec![
        Attribute {
          key: "title".to_string(),
          value: AttributeValue::Ref("this is a test snippet"),
        },
        Attribute {
          key: "content".to_string(),
          value: AttributeValue::Ref(code),
        },
      ],
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_embedded_code_block() -> Result<()> {
  let input = r#"
[source, asciidoc]
.this is a test snippet
....
this is an embedded asciidoc snippet

[source, lua]
.this is a embedded snippet
----------------------------------------
require "mytestmodule"

----------------------------------------

asciidoctrine dont sees it.
....
"#;

  let code = r#"this is an embedded asciidoc snippet

[source, lua]
.this is a embedded snippet
----------------------------------------
require "mytestmodule"

----------------------------------------

asciidoctrine dont sees it."#;

  let ast = AST {
    content: input,
    elements: vec![ElementSpan {
      source: None,
      content: input.trim(),
      element: Element::TypedBlock {
        kind: BlockType::Listing,
      },
      start: 1,
      end: 268,
      start_line: 2,
      start_col: 1,
      end_line: 15,
      end_col: 5,
      children: Vec::new(),
      positional_attributes: vec![
        AttributeValue::Ref("source"),
        AttributeValue::Ref("asciidoc"),
      ],
      attributes: vec![
        Attribute {
          key: "title".to_string(),
          value: AttributeValue::Ref("this is a test snippet"),
        },
        Attribute {
          key: "content".to_string(),
          value: AttributeValue::Ref(code),
        },
      ],
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

// --------------------------------------------------------------------------
// Paragraphs
// --------------------------------------------------------------------------

#[test]
fn parse_basic_paragraph_with_links_and_references() -> Result<()> {
  let input = r#"
This is a basic paragraph. It has a link to https://www.mytestsite.org[A test website] and
it has an internal <<reference>>. Both should be parsed.

"#;

  let ast = AST {
    content: input,
    elements: vec![ElementSpan {
      source: None,
      content: input.trim(),
      element: Element::Paragraph,
      start: 1,
      end: 148,
      start_line: 2,
      start_col: 1,
      end_line: 3,
      end_col: 57,
      children: vec![
        ElementSpan {
          source: None,
          content: "This is a basic paragraph. It has a link to ",
          element: Element::Text,
          start: 1,
          end: 45,
          start_line: 2,
          start_col: 1,
          end_line: 2,
          end_col: 45,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
        ElementSpan {
          source: None,
          content: "https://www.mytestsite.org[A test website]",
          element: Element::Link,
          start: 45,
          end: 87,
          start_line: 2,
          start_col: 45,
          end_line: 2,
          end_col: 87,
          children: Vec::new(),
          positional_attributes: vec![AttributeValue::Ref("A test website")],
          attributes: vec![
            Attribute {
              key: "url".to_string(),
              value: AttributeValue::Ref("https://www.mytestsite.org"),
            },
            Attribute {
              key: "protocol".to_string(),
              value: AttributeValue::Ref("https"),
            },
          ],
        },
        ElementSpan {
          source: None,
          content: " and\nit has an internal ",
          element: Element::Text,
          start: 87,
          end: 111,
          start_line: 2,
          start_col: 87,
          end_line: 3,
          end_col: 20,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
        ElementSpan {
          source: None,
          content: "<<reference>>",
          element: Element::XRef,
          start: 111,
          end: 124,
          start_line: 3,
          start_col: 20,
          end_line: 3,
          end_col: 33,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: vec![Attribute {
            key: "id".to_string(),
            value: AttributeValue::Ref("reference"),
          }],
        },
        ElementSpan {
          source: None,
          content: ". Both should be parsed.",
          element: Element::Text,
          start: 124,
          end: 148,
          start_line: 3,
          start_col: 33,
          end_line: 3,
          end_col: 57,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
      ],
      positional_attributes: Vec::new(),
      attributes: Vec::new(),
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_basic_paragraph_with_inline_anchor() -> Result<()> {
  let input = r#"
This is a basic paragraph. It has an inline [[myanchor]]`anchor`.

"#;

  let ast = AST {
    content: input,
    elements: vec![ElementSpan {
      source: None,
      content: input.trim(),
      element: Element::Paragraph,
      start: 1,
      end: 66,
      start_line: 2,
      start_col: 1,
      end_line: 2,
      end_col: 66,
      children: vec![
        ElementSpan {
          source: None,
          content: "This is a basic paragraph. It has an inline ",
          element: Element::Text,
          start: 1,
          end: 45,
          start_line: 2,
          start_col: 1,
          end_line: 2,
          end_col: 45,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
        ElementSpan {
          source: None,
          content: "[[myanchor]]`anchor`",
          element: Element::Styled,
          start: 45,
          end: 65,
          start_line: 2,
          start_col: 45,
          end_line: 2,
          end_col: 65,
          children: Vec::new(),
          positional_attributes: vec![],
          attributes: vec![
            Attribute {
              key: "style".to_string(),
              value: AttributeValue::Ref("monospaced"),
            },
            Attribute {
              key: "content".to_string(),
              value: AttributeValue::String("anchor".to_string()),
            },
            Attribute {
              key: "anchor".to_string(),
              value: AttributeValue::Ref("myanchor"),
            },
          ],
        },
        ElementSpan {
          source: None,
          content: ".",
          element: Element::Text,
          start: 65,
          end: 66,
          start_line: 2,
          start_col: 65,
          end_line: 2,
          end_col: 66,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
      ],
      positional_attributes: Vec::new(),
      attributes: Vec::new(),
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

// TODO Link, References
// TODO Links mit Leerzeichen in der Attribut Liste (Würde ich das auch in anderen Attribut Listen zulassen?)
// TODO bold, italian, auch ob es in einem Wort ignoriert wird
// Attributliste oder Anchor zu Beginn eines Paragraphs

// --------------------------------------------------------------------------
// Lists
// --------------------------------------------------------------------------

#[test]
fn parse_bullet_list() -> Result<()> {
  let input = r#"
* Item 1
* Item 2
* Item 3
"#;

  let ast = AST {
    content: input,
    elements: vec![ElementSpan {
      source: None,
      content: input.trim_start(),
      element: Element::List(ListType::Bullet),
      start: 1,
      end: 28,
      start_line: 2,
      start_col: 1,
      end_line: 5,
      end_col: 1,
      children: vec![
        ElementSpan {
          source: None,
          content: "* Item 1\n",
          element: Element::ListItem(1),
          start: 1,
          end: 10,
          start_line: 2,
          start_col: 1,
          end_line: 3,
          end_col: 1,
          children: vec![ElementSpan {
            source: None,
            content: "Item 1",
            start: 3,
            end: 9,
            start_line: 2,
            start_col: 3,
            end_line: 2,
            end_col: 9,
            element: Element::Paragraph,
            children: vec![ElementSpan {
              source: None,
              content: "Item 1",
              start: 3,
              end: 9,
              start_line: 2,
              start_col: 3,
              end_line: 2,
              end_col: 9,
              element: Element::Text,
              children: vec![],
              positional_attributes: vec![],
              attributes: vec![],
            }],
            positional_attributes: vec![],
            attributes: vec![],
          }],
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
        ElementSpan {
          source: None,
          content: "* Item 2\n",
          element: Element::ListItem(1),
          start: 10,
          end: 19,
          start_line: 3,
          start_col: 1,
          end_line: 4,
          end_col: 1,
          children: vec![ElementSpan {
            source: None,
            content: "Item 2",
            start: 12,
            end: 18,
            start_line: 3,
            start_col: 3,
            end_line: 3,
            end_col: 9,
            element: Element::Paragraph,
            children: vec![ElementSpan {
              source: None,
              content: "Item 2",
              start: 12,
              end: 18,
              start_line: 3,
              start_col: 3,
              end_line: 3,
              end_col: 9,
              element: Element::Text,
              children: vec![],
              positional_attributes: vec![],
              attributes: vec![],
            }],
            positional_attributes: vec![],
            attributes: vec![],
          }],
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
        ElementSpan {
          source: None,
          content: "* Item 3\n",
          element: Element::ListItem(1),
          start: 19,
          end: 28,
          start_line: 4,
          start_col: 1,
          end_line: 5,
          end_col: 1,
          children: vec![ElementSpan {
            source: None,
            content: "Item 3",
            start: 21,
            end: 27,
            start_line: 4,
            start_col: 3,
            end_line: 4,
            end_col: 9,
            element: Element::Paragraph,
            children: vec![ElementSpan {
              source: None,
              content: "Item 3",
              start: 21,
              end: 27,
              start_line: 4,
              start_col: 3,
              end_line: 4,
              end_col: 9,
              element: Element::Text,
              children: vec![],
              positional_attributes: vec![],
              attributes: vec![],
            }],
            positional_attributes: vec![],
            attributes: vec![],
          }],
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
      ],
      positional_attributes: Vec::new(),
      attributes: Vec::new(),
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_nested_bullet_list() -> Result<()> {
  let input = r#"
* Item 1
*** Item 2
** Item 3
"#;

  let ast = AST {
    content: input,
    elements: vec![ElementSpan {
      source: None,
      content: input.trim_start(),
      element: Element::List(ListType::Bullet),
      start: 1,
      end: 31,
      start_line: 2,
      start_col: 1,
      end_line: 5,
      end_col: 1,
      children: vec![
        ElementSpan {
          source: None,
          content: "* Item 1\n",
          element: Element::ListItem(1),
          start: 1,
          end: 10,
          start_line: 2,
          start_col: 1,
          end_line: 3,
          end_col: 1,
          children: vec![ElementSpan {
            source: None,
            content: "Item 1",
            start: 3,
            end: 9,
            start_line: 2,
            start_col: 3,
            end_line: 2,
            end_col: 9,
            element: Element::Paragraph,
            children: vec![ElementSpan {
              source: None,
              content: "Item 1",
              start: 3,
              end: 9,
              start_line: 2,
              start_col: 3,
              end_line: 2,
              end_col: 9,
              element: Element::Text,
              children: vec![],
              positional_attributes: vec![],
              attributes: vec![],
            }],
            positional_attributes: vec![],
            attributes: vec![],
          }],
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
        ElementSpan {
          source: None,
          content: "*** Item 2\n",
          element: Element::ListItem(3),
          start: 10,
          end: 21,
          start_line: 3,
          start_col: 1,
          end_line: 4,
          end_col: 1,
          children: vec![ElementSpan {
            source: None,
            content: "Item 2",
            start: 14,
            end: 20,
            start_line: 3,
            start_col: 5,
            end_line: 3,
            end_col: 11,
            element: Element::Paragraph,
            children: vec![ElementSpan {
              source: None,
              content: "Item 2",
              start: 14,
              end: 20,
              start_line: 3,
              start_col: 5,
              end_line: 3,
              end_col: 11,
              element: Element::Text,
              children: vec![],
              positional_attributes: vec![],
              attributes: vec![],
            }],
            positional_attributes: vec![],
            attributes: vec![],
          }],
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
        ElementSpan {
          source: None,
          content: "** Item 3\n",
          element: Element::ListItem(2),
          start: 21,
          end: 31,
          start_line: 4,
          start_col: 1,
          end_line: 5,
          end_col: 1,
          children: vec![ElementSpan {
            source: None,
            content: "Item 3",
            start: 24,
            end: 30,
            start_line: 4,
            start_col: 4,
            end_line: 4,
            end_col: 10,
            element: Element::Paragraph,
            children: vec![ElementSpan {
              source: None,
              content: "Item 3",
              start: 24,
              end: 30,
              start_line: 4,
              start_col: 4,
              end_line: 4,
              end_col: 10,
              element: Element::Text,
              children: vec![],
              positional_attributes: vec![],
              attributes: vec![],
            }],
            positional_attributes: vec![],
            attributes: vec![],
          }],
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        },
      ],
      positional_attributes: Vec::new(),
      attributes: Vec::new(),
    }],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

// Bullet Lists, Numbered Lists, Attribute Lists, Checked Lists
// List Continuation, Blocks in Lists

// TODO Tables

// --------------------------------------------------------------------------
// Include Macro
// --------------------------------------------------------------------------

#[test]
fn parse_basic_include() -> Result<()> {
  let input = r#"This is some intro text.

include::included.adoc[]

This is some outro text.
"#;

  let included_content = r#"This is included content.
"#;

  let ast = AST {
    content: input,
    elements: vec![
      ElementSpan {
        source: None,
        content: "This is some intro text.",
        element: Element::Paragraph,
        start: 0,
        end: 24,
        start_line: 1,
        start_col: 1,
        end_line: 1,
        end_col: 25,
        children: vec![ElementSpan {
          source: None,
          content: "This is some intro text.",
          element: Element::Text,
          start: 0,
          end: 24,
          start_line: 1,
          start_col: 1,
          end_line: 1,
          end_col: 25,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
      ElementSpan {
        source: None,
        content: "include::included.adoc[]",
        element: Element::IncludeElement(IncludeElement::from_data(
          included_content.to_string(),
          AST {
            content: included_content,
            elements: vec![ElementSpan {
              source: None,
              content: "This is included content.",
              element: Element::Paragraph,
              start: 0,
              end: 25,
              start_line: 1,
              start_col: 1,
              end_line: 1,
              end_col: 26,
              children: vec![ElementSpan {
                source: None,
                content: "This is included content.",
                element: Element::Text,
                start: 0,
                end: 25,
                start_line: 1,
                start_col: 1,
                end_line: 1,
                end_col: 26,
                children: Vec::new(),
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              }],
              positional_attributes: Vec::new(),
              attributes: Vec::new(),
            }],
            attributes: vec![Attribute {
              key: "source".to_string(),
              value: AttributeValue::String("included.adoc".to_string()),
            }],
          },
        )),
        start: 26,
        end: 50,
        start_line: 3,
        start_col: 1,
        end_line: 3,
        end_col: 25,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![Attribute {
          key: "path".to_string(),
          value: AttributeValue::Ref("included.adoc"),
        }],
      },
      ElementSpan {
        source: None,
        content: "This is some outro text.",
        element: Element::Paragraph,
        start: 52,
        end: 76,
        start_line: 5,
        start_col: 1,
        end_line: 5,
        end_col: 25,
        children: vec![ElementSpan {
          source: None,
          content: "This is some outro text.",
          element: Element::Text,
          start: 52,
          end: 76,
          start_line: 5,
          start_col: 1,
          end_line: 5,
          end_col: 25,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
    ],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  env.write("included.adoc", included_content)?;
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_include_with_lines() -> Result<()> {
  let input = r#"Here's a code snippet:

include::code.rs[lines=2..4]

That was from the middle of the file.
"#;

  let included_file = r#"fn main() {
    println!("Hello");
    println!("World");
    println!("!");
}
"#;

  let expected_content = r#"    println!("Hello");
    println!("World");
    println!("!");
"#;

  let ast = AST {
    content: input,
    elements: vec![
      ElementSpan {
        source: None,
        content: "Here's a code snippet:",
        element: Element::Paragraph,
        start: 0,
        end: 22,
        start_line: 1,
        start_col: 1,
        end_line: 1,
        end_col: 23,
        children: vec![ElementSpan {
          source: None,
          content: "Here's a code snippet:",
          element: Element::Text,
          start: 0,
          end: 22,
          start_line: 1,
          start_col: 1,
          end_line: 1,
          end_col: 23,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
      ElementSpan {
        source: None,
        content: "include::code.rs[lines=2..4]",
        element: Element::IncludeElement(IncludeElement::from_data(
          included_file.to_string(),
          AST {
            content: expected_content,
            elements: vec![ElementSpan {
              source: Some("code.rs".to_string()),
              content: expected_content.trim(),
              element: Element::Paragraph,
              start: 4,
              end: 64,
              start_line: 1,
              start_col: 5,
              end_line: 3,
              end_col: 19,
              children: vec![ElementSpan {
                source: None,
                content: expected_content.trim(),
                element: Element::Text,
                start: 4,
                end: 64,
                start_line: 1,
                start_col: 5,
                end_line: 3,
                end_col: 23,
                children: Vec::new(),
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              }],
              positional_attributes: Vec::new(),
              attributes: Vec::new(),
            }],
            attributes: vec![Attribute {
              key: "source".to_string(),
              value: AttributeValue::String("code.rs".to_string()),
            }],
          },
        )),
        start: 24,
        end: 52,
        start_line: 3,
        start_col: 1,
        end_line: 3,
        end_col: 29,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![
          Attribute {
            key: "path".to_string(),
            value: AttributeValue::Ref("code.rs"),
          },
          Attribute {
            key: "lines".to_string(),
            value: AttributeValue::Ref("2..4"),
          },
        ],
      },
      ElementSpan {
        source: None,
        content: "That was from the middle of the file.",
        element: Element::Paragraph,
        start: 54,
        end: 91,
        start_line: 5,
        start_col: 1,
        end_line: 5,
        end_col: 38,
        children: vec![ElementSpan {
          source: None,
          content: "That was from the middle of the file.",
          element: Element::Text,
          start: 54,
          end: 91,
          start_line: 5,
          start_col: 1,
          end_line: 5,
          end_col: 38,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
    ],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  env.write("code.rs", included_file)?;
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_include_with_tag() -> Result<()> {
  let input = r#"== Documentation Section

Let's include only the relevant part:

include::example.adoc[tag=content]

And now back to the main document.
"#;

  let included_file = r#"Some intro text

// tag::content[]
This is the tagged content.

It has multiple paragraphs.
// end::content[]

Some outro text
"#;

  let expected_content = r#"This is the tagged content.

It has multiple paragraphs.
"#;

  let ast = AST {
    content: input,
    elements: vec![
      ElementSpan {
        source: None,
        content: "== Documentation Section",
        element: Element::Title { level: 2 },
        start: 0,
        end: 24,
        start_line: 1,
        start_col: 1,
        end_line: 1,
        end_col: 25,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![Attribute {
          key: "name".to_string(),
          value: AttributeValue::Ref("Documentation Section"),
        }],
      },
      ElementSpan {
        source: None,
        content: "Let's include only the relevant part:",
        element: Element::Paragraph,
        start: 26,
        end: 63,
        start_line: 3,
        start_col: 1,
        end_line: 3,
        end_col: 38,
        children: vec![ElementSpan {
          source: None,
          content: "Let's include only the relevant part:",
          element: Element::Text,
          start: 26,
          end: 63,
          start_line: 3,
          start_col: 1,
          end_line: 3,
          end_col: 38,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
      ElementSpan {
        source: None,
        content: "include::example.adoc[tag=content]",
        element: Element::IncludeElement(IncludeElement::from_data(
          included_file.to_string(),
          AST {
            content: expected_content,
            elements: vec![
              ElementSpan {
                source: Some("example.adoc".to_string()),
                content: "This is the tagged content.",
                element: Element::Paragraph,
                start: 0,
                end: 27,
                start_line: 1,
                start_col: 1,
                end_line: 1,
                end_col: 28,
                children: vec![ElementSpan {
                  source: None,
                  content: "This is the tagged content.",
                  element: Element::Text,
                  start: 0,
                  end: 27,
                  start_line: 1,
                  start_col: 1,
                  end_line: 1,
                  end_col: 28,
                  children: Vec::new(),
                  positional_attributes: Vec::new(),
                  attributes: Vec::new(),
                }],
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              },
              ElementSpan {
                source: Some("example.adoc".to_string()),
                content: "It has multiple paragraphs.",
                element: Element::Paragraph,
                start: 29,
                end: 56,
                start_line: 3,
                start_col: 1,
                end_line: 3,
                end_col: 28,
                children: vec![ElementSpan {
                  source: None,
                  content: "It has multiple paragraphs.",
                  element: Element::Text,
                  start: 29,
                  end: 56,
                  start_line: 3,
                  start_col: 1,
                  end_line: 3,
                  end_col: 28,
                  children: Vec::new(),
                  positional_attributes: Vec::new(),
                  attributes: Vec::new(),
                }],
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              },
            ],
            attributes: vec![Attribute {
              key: "source".to_string(),
              value: AttributeValue::String("example.adoc".to_string()),
            }],
          },
        )),
        start: 65,
        end: 99,
        start_line: 5,
        start_col: 1,
        end_line: 5,
        end_col: 35,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![
          Attribute {
            key: "path".to_string(),
            value: AttributeValue::Ref("example.adoc"),
          },
          Attribute {
            key: "tag".to_string(),
            value: AttributeValue::Ref("content"),
          },
        ],
      },
      ElementSpan {
        source: None,
        content: "And now back to the main document.",
        element: Element::Paragraph,
        start: 101,
        end: 135,
        start_line: 7,
        start_col: 1,
        end_line: 7,
        end_col: 35,
        children: vec![ElementSpan {
          source: None,
          content: "And now back to the main document.",
          element: Element::Text,
          start: 101,
          end: 135,
          start_line: 7,
          start_col: 1,
          end_line: 7,
          end_col: 35,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
    ],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  env.write("example.adoc", included_file)?;
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_include_with_leveloffset() -> Result<()> {
  let input = r#"= Document Title

== Main Section

This section includes a chapter:

include::chapter.adoc[leveloffset=+1]

The chapter has been included above.
"#;

  let included_file = r#"== Chapter Title

This is chapter content.
"#;

  let ast = AST {
    content: input,
    elements: vec![
      ElementSpan {
        source: None,
        content: "= Document Title",
        element: Element::Title { level: 1 },
        start: 0,
        end: 16,
        start_line: 1,
        start_col: 1,
        end_line: 1,
        end_col: 17,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![Attribute {
          key: "name".to_string(),
          value: AttributeValue::Ref("Document Title"),
        }],
      },
      ElementSpan {
        source: None,
        content: "== Main Section",
        element: Element::Title { level: 2 },
        start: 18,
        end: 33,
        start_line: 3,
        start_col: 1,
        end_line: 3,
        end_col: 16,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![Attribute {
          key: "name".to_string(),
          value: AttributeValue::Ref("Main Section"),
        }],
      },
      ElementSpan {
        source: None,
        content: "This section includes a chapter:",
        element: Element::Paragraph,
        start: 35,
        end: 67,
        start_line: 5,
        start_col: 1,
        end_line: 5,
        end_col: 33,
        children: vec![ElementSpan {
          source: None,
          content: "This section includes a chapter:",
          element: Element::Text,
          start: 35,
          end: 67,
          start_line: 5,
          start_col: 1,
          end_line: 5,
          end_col: 33,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
      ElementSpan {
        source: None,
        content: "include::chapter.adoc[leveloffset=+1]",
        element: Element::IncludeElement(IncludeElement::from_data(
          included_file.to_string(),
          AST {
            content: included_file,
            elements: vec![
              ElementSpan {
                source: Some("chapter.adoc".to_string()),
                content: "== Chapter Title",
                element: Element::Title { level: 3 },
                start: 0,
                end: 16,
                start_line: 1,
                start_col: 1,
                end_line: 1,
                end_col: 17,
                children: Vec::new(),
                positional_attributes: Vec::new(),
                attributes: vec![Attribute {
                  key: "name".to_string(),
                  value: AttributeValue::Ref("Chapter Title"),
                }],
              },
              ElementSpan {
                source: Some("chapter.adoc".to_string()),
                content: "This is chapter content.",
                element: Element::Paragraph,
                start: 18,
                end: 42,
                start_line: 3,
                start_col: 1,
                end_line: 3,
                end_col: 25,
                children: vec![ElementSpan {
                  source: None,
                  content: "This is chapter content.",
                  element: Element::Text,
                  start: 18,
                  end: 42,
                  start_line: 3,
                  start_col: 1,
                  end_line: 3,
                  end_col: 25,
                  children: Vec::new(),
                  positional_attributes: Vec::new(),
                  attributes: Vec::new(),
                }],
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              },
            ],
            attributes: vec![Attribute {
              key: "source".to_string(),
              value: AttributeValue::String("chapter.adoc".to_string()),
            }],
          },
        )),
        start: 69,
        end: 106,
        start_line: 7,
        start_col: 1,
        end_line: 7,
        end_col: 38,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![
          Attribute {
            key: "path".to_string(),
            value: AttributeValue::Ref("chapter.adoc"),
          },
          Attribute {
            key: "leveloffset".to_string(),
            value: AttributeValue::Ref("+1"),
          },
        ],
      },
      ElementSpan {
        source: None,
        content: "The chapter has been included above.",
        element: Element::Paragraph,
        start: 108,
        end: 144,
        start_line: 9,
        start_col: 1,
        end_line: 9,
        end_col: 37,
        children: vec![ElementSpan {
          source: None,
          content: "The chapter has been included above.",
          element: Element::Text,
          start: 108,
          end: 144,
          start_line: 9,
          start_col: 1,
          end_line: 9,
          end_col: 37,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
    ],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  env.write("chapter.adoc", included_file)?;
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_include_with_anchor() -> Result<()> {
  let input = r#"You can reference this included section <<my-include>>.

[[my-include]]
include::included.adoc[]

More content after the include.
"#;

  let included_content = r#"Included paragraph.
"#;

  let ast = AST {
    content: input,
    elements: vec![
      ElementSpan {
        source: None,
        content: "You can reference this included section <<my-include>>.",
        element: Element::Paragraph,
        start: 0,
        end: 55,
        start_line: 1,
        start_col: 1,
        end_line: 1,
        end_col: 56,
        children: vec![
          ElementSpan {
            source: None,
            content: "You can reference this included section ",
            element: Element::Text,
            start: 0,
            end: 40,
            start_line: 1,
            start_col: 1,
            end_line: 1,
            end_col: 41,
            children: Vec::new(),
            positional_attributes: Vec::new(),
            attributes: Vec::new(),
          },
          ElementSpan {
            source: None,
            content: "<<my-include>>",
            element: Element::XRef,
            start: 40,
            end: 54,
            start_line: 1,
            start_col: 41,
            end_line: 1,
            end_col: 55,
            children: Vec::new(),
            positional_attributes: Vec::new(),
            attributes: vec![Attribute {
              key: "id".to_string(),
              value: AttributeValue::Ref("my-include"),
            }],
          },
          ElementSpan {
            source: None,
            content: ".",
            element: Element::Text,
            start: 54,
            end: 55,
            start_line: 1,
            start_col: 55,
            end_line: 1,
            end_col: 56,
            children: Vec::new(),
            positional_attributes: Vec::new(),
            attributes: Vec::new(),
          },
        ],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
      ElementSpan {
        source: None,
        content: "[[my-include]]\ninclude::included.adoc[]",
        element: Element::IncludeElement(IncludeElement::from_data(
          included_content.to_string(),
          AST {
            content: included_content,
            elements: vec![ElementSpan {
              source: Some("included.adoc".to_string()),
              content: "Included paragraph.",
              element: Element::Paragraph,
              start: 0,
              end: 19,
              start_line: 1,
              start_col: 1,
              end_line: 1,
              end_col: 20,
              children: vec![ElementSpan {
                source: None,
                content: "Included paragraph.",
                element: Element::Text,
                start: 0,
                end: 19,
                start_line: 1,
                start_col: 1,
                end_line: 1,
                end_col: 20,
                children: Vec::new(),
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              }],
              positional_attributes: Vec::new(),
              attributes: Vec::new(),
            }],
            attributes: vec![Attribute {
              key: "source".to_string(),
              value: AttributeValue::String("included.adoc".to_string()),
            }],
          },
        )),
        start: 57,
        end: 96,
        start_line: 3,
        start_col: 1,
        end_line: 4,
        end_col: 25,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![
          Attribute {
            key: "anchor".to_string(),
            value: AttributeValue::Ref("my-include"),
          },
          Attribute {
            key: "path".to_string(),
            value: AttributeValue::Ref("included.adoc"),
          },
        ],
      },
      ElementSpan {
        source: None,
        content: "More content after the include.",
        element: Element::Paragraph,
        start: 98,
        end: 129,
        start_line: 6,
        start_col: 1,
        end_line: 6,
        end_col: 32,
        children: vec![ElementSpan {
          source: None,
          content: "More content after the include.",
          element: Element::Text,
          start: 98,
          end: 129,
          start_line: 6,
          start_col: 1,
          end_line: 6,
          end_col: 32,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
    ],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  env.write("included.adoc", included_content)?;
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_nested_include() -> Result<()> {
  let input = r#"= Master Document

Here we include a parent document:

include::parent.adoc[]

Back to the master document.
"#;

  let parent_content = r#"Parent intro.

include::child.adoc[]

Parent outro.
"#;

  let child_content = r#"Child content.
"#;

  let ast = AST {
    content: input,
    elements: vec![
      ElementSpan {
        source: None,
        content: "= Master Document",
        element: Element::Title { level: 1 },
        start: 0,
        end: 17,
        start_line: 1,
        start_col: 1,
        end_line: 1,
        end_col: 18,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![Attribute {
          key: "name".to_string(),
          value: AttributeValue::Ref("Master Document"),
        }],
      },
      ElementSpan {
        source: None,
        content: "Here we include a parent document:",
        element: Element::Paragraph,
        start: 19,
        end: 53,
        start_line: 3,
        start_col: 1,
        end_line: 3,
        end_col: 35,
        children: vec![ElementSpan {
          source: None,
          content: "Here we include a parent document:",
          element: Element::Text,
          start: 19,
          end: 53,
          start_line: 3,
          start_col: 1,
          end_line: 3,
          end_col: 35,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
      ElementSpan {
        source: None,
        content: "include::parent.adoc[]",
        element: Element::IncludeElement(IncludeElement::from_data(
          parent_content.to_string(),
          AST {
            content: parent_content,
            elements: vec![
              ElementSpan {
                source: Some("parent.adoc".to_string()),
                content: "Parent intro.",
                element: Element::Paragraph,
                start: 0,
                end: 13,
                start_line: 1,
                start_col: 1,
                end_line: 1,
                end_col: 14,
                children: vec![ElementSpan {
                  source: None,
                  content: "Parent intro.",
                  element: Element::Text,
                  start: 0,
                  end: 13,
                  start_line: 1,
                  start_col: 1,
                  end_line: 1,
                  end_col: 14,
                  children: Vec::new(),
                  positional_attributes: Vec::new(),
                  attributes: Vec::new(),
                }],
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              },
              ElementSpan {
                source: Some("parent.adoc".to_string()),
                content: "include::child.adoc[]",
                element: Element::IncludeElement(IncludeElement::from_data(
                  child_content.to_string(),
                  AST {
                    content: child_content,
                    elements: vec![ElementSpan {
                      source: Some("child.adoc".to_string()),
                      content: "Child content.",
                      element: Element::Paragraph,
                      start: 0,
                      end: 14,
                      start_line: 1,
                      start_col: 1,
                      end_line: 1,
                      end_col: 15,
                      children: vec![ElementSpan {
                        source: None,
                        content: "Child content.",
                        element: Element::Text,
                        start: 0,
                        end: 14,
                        start_line: 1,
                        start_col: 1,
                        end_line: 1,
                        end_col: 15,
                        children: Vec::new(),
                        positional_attributes: Vec::new(),
                        attributes: Vec::new(),
                      }],
                      positional_attributes: Vec::new(),
                      attributes: Vec::new(),
                    }],
                    attributes: vec![Attribute {
                      key: "source".to_string(),
                      value: AttributeValue::String("child.adoc".to_string()),
                    }],
                  },
                )),
                start: 15,
                end: 36,
                start_line: 3,
                start_col: 1,
                end_line: 3,
                end_col: 22,
                children: Vec::new(),
                positional_attributes: Vec::new(),
                attributes: vec![Attribute {
                  key: "path".to_string(),
                  value: AttributeValue::Ref("child.adoc"),
                }],
              },
              ElementSpan {
                source: Some("parent.adoc".to_string()),
                content: "Parent outro.",
                element: Element::Paragraph,
                start: 38,
                end: 51,
                start_line: 5,
                start_col: 1,
                end_line: 5,
                end_col: 14,
                children: vec![ElementSpan {
                  source: None,
                  content: "Parent outro.",
                  element: Element::Text,
                  start: 38,
                  end: 51,
                  start_line: 5,
                  start_col: 1,
                  end_line: 5,
                  end_col: 14,
                  children: Vec::new(),
                  positional_attributes: Vec::new(),
                  attributes: Vec::new(),
                }],
                positional_attributes: Vec::new(),
                attributes: Vec::new(),
              },
            ],
            attributes: vec![Attribute {
              key: "source".to_string(),
              value: AttributeValue::String("parent.adoc".to_string()),
            }],
          },
        )),
        start: 55,
        end: 77,
        start_line: 5,
        start_col: 1,
        end_line: 5,
        end_col: 23,
        children: Vec::new(),
        positional_attributes: Vec::new(),
        attributes: vec![Attribute {
          key: "path".to_string(),
          value: AttributeValue::Ref("parent.adoc"),
        }],
      },
      ElementSpan {
        source: None,
        content: "Back to the master document.",
        element: Element::Paragraph,
        start: 79,
        end: 107,
        start_line: 7,
        start_col: 1,
        end_line: 7,
        end_col: 29,
        children: vec![ElementSpan {
          source: None,
          content: "Back to the master document.",
          element: Element::Text,
          start: 79,
          end: 107,
          start_line: 7,
          start_col: 1,
          end_line: 7,
          end_col: 29,
          children: Vec::new(),
          positional_attributes: Vec::new(),
          attributes: Vec::new(),
        }],
        positional_attributes: Vec::new(),
        attributes: Vec::new(),
      },
    ],
    attributes: Vec::new(),
  };

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  env.write("parent.adoc", parent_content)?;
  env.write("child.adoc", child_content)?;
  assert_eq!(ast, reader.parse(input, &opts, &mut env)?);
  Ok(())
}

#[test]
fn parse_include_nonexistent_file() -> Result<()> {
  let input = r#"This document tries to include a missing file:

include::missing.adoc[]

This line appears after the failed include.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());

  // Missing files are represented as error nodes; assert the entire document.
  let ast = reader.parse(input, &opts, &mut env)?;
  assert_eq!(expected_ast(input, vec![
    expected_paragraph(input, "This document tries to include a missing file:"),
    expected_piece(input, "include::missing.adoc[]", Element::Error("File not found".to_string()))
      .add_attribute(expected_attribute("path", "missing.adoc")),
    expected_paragraph(input, "This line appears after the failed include."),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Admonition Blocks
// --------------------------------------------------------------------------

#[test]
fn parse_note_admonition() -> Result<()> {
  let input = r#"NOTE: This is a simple note.

This is a paragraph after the note.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, "NOTE: This is a simple note.", Element::TypedBlock { kind: BlockType::Example })
      .add_positional_attribute(AttributeValue::Ref("NOTE"))
      .add_child(expected_paragraph(input, "This is a simple note.")),
    expected_paragraph(input, "This is a paragraph after the note."),
  ]), ast);
  Ok(())
}

#[test]
fn parse_admonition_block() -> Result<()> {
  let input = r#"[WARNING]
====
This is a warning block.

It can contain multiple paragraphs.
====
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::TypedBlock { kind: BlockType::Example })
      .add_positional_attribute(AttributeValue::Ref("WARNING"))
      .add_attribute(expected_attribute("content", "This is a warning block.\n\nIt can contain multiple paragraphs."))
      .add_child(expected_paragraph(input, "This is a warning block."))
      .add_child(expected_paragraph(input, "It can contain multiple paragraphs.")),
  ]), ast);
  Ok(())
}

#[test]
fn parse_all_admonition_types() -> Result<()> {
  let input = r#"NOTE: Note text

TIP: Tip text

IMPORTANT: Important text

WARNING: Warning text

CAUTION: Caution text
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, "NOTE: Note text", Element::TypedBlock { kind: BlockType::Example })
      .add_positional_attribute(AttributeValue::Ref("NOTE"))
      .add_child(expected_paragraph(input, "Note text")),
    expected_piece(input, "TIP: Tip text", Element::TypedBlock { kind: BlockType::Example })
      .add_positional_attribute(AttributeValue::Ref("TIP"))
      .add_child(expected_paragraph(input, "Tip text")),
    expected_piece(input, "IMPORTANT: Important text", Element::TypedBlock { kind: BlockType::Example })
      .add_positional_attribute(AttributeValue::Ref("IMPORTANT"))
      .add_child(expected_paragraph(input, "Important text")),
    expected_piece(input, "WARNING: Warning text", Element::TypedBlock { kind: BlockType::Example })
      .add_positional_attribute(AttributeValue::Ref("WARNING"))
      .add_child(expected_paragraph(input, "Warning text")),
    expected_piece(input, "CAUTION: Caution text", Element::TypedBlock { kind: BlockType::Example })
      .add_positional_attribute(AttributeValue::Ref("CAUTION"))
      .add_child(expected_paragraph(input, "Caution text")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Quote Blocks
// --------------------------------------------------------------------------

#[test]
fn parse_quote_block() -> Result<()> {
  let input = r#"[quote, Abraham Lincoln, Address delivered at the dedication of the Cemetery at Gettysburg]
____
Four score and seven years ago our fathers brought forth
on this continent a new nation...
____
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::TypedBlock { kind: BlockType::Quote })
      .add_positional_attribute(AttributeValue::Ref("quote"))
      .add_positional_attribute(AttributeValue::Ref("Abraham Lincoln"))
      .add_positional_attribute(AttributeValue::Ref("Address delivered at the dedication of the Cemetery at Gettysburg"))
      .add_attribute(expected_attribute("content", "Four score and seven years ago our fathers brought forth\non this continent a new nation...")),
  ]), ast);
  Ok(())
}

#[test]
fn parse_quote_block_without_attribution() -> Result<()> {
  let input = r#"____
A quote without attribution.
____
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::TypedBlock { kind: BlockType::Quote })
      .add_attribute(expected_attribute("content", "A quote without attribution.")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Sidebar Blocks
// --------------------------------------------------------------------------

#[test]
fn parse_sidebar_block() -> Result<()> {
  let input = r#".Optional Title
****
This is content in a sidebar.

It can contain multiple paragraphs.
****
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::TypedBlock { kind: BlockType::Sidebar })
      .add_attribute(expected_attribute("title", "Optional Title"))
      .add_attribute(expected_attribute("content", "This is content in a sidebar.\n\nIt can contain multiple paragraphs.")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Open Blocks
// --------------------------------------------------------------------------

#[test]
fn parse_open_block() -> Result<()> {
  let input = r#"--
This is an open block.

It can contain any content.
--
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::TypedBlock { kind: BlockType::Example })
      .add_attribute(expected_attribute("content", "This is an open block.\n\nIt can contain any content."))
      .add_child(expected_paragraph(input, "This is an open block."))
      .add_child(expected_paragraph(input, "It can contain any content.")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Passthrough Blocks
// --------------------------------------------------------------------------

#[test]
fn parse_passthrough_block() -> Result<()> {
  let input = r#"++++
<div class="custom">
  <p>Raw HTML content</p>
</div>
++++
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::TypedBlock { kind: BlockType::Passtrough })
      .add_attribute(expected_attribute("content", "<div class=\"custom\">\n  <p>Raw HTML content</p>\n</div>")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Verse Blocks
// --------------------------------------------------------------------------

#[test]
fn parse_verse_block() -> Result<()> {
  let input = r#"[verse, Carl Sandburg, Fog]
____
The fog comes
on little cat feet.
____
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::TypedBlock { kind: BlockType::Quote })
      .add_positional_attribute(AttributeValue::Ref("verse"))
      .add_positional_attribute(AttributeValue::Ref("Carl Sandburg"))
      .add_positional_attribute(AttributeValue::Ref("Fog"))
      .add_attribute(expected_attribute("content", "The fog comes\non little cat feet.")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Inline Formatting - Subscript/Superscript
// --------------------------------------------------------------------------

#[test]
fn parse_subscript() -> Result<()> {
  let input = r#"The water molecule is H~2~O.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "The water molecule is H", Element::Text),
    expected_styled(input, "~2~", "subscript", "2"),
    expected_span(input, input.find("~2~").unwrap() + 3, "O.", Element::Text),
  ])]), ast);
  Ok(())
}

#[test]
fn parse_superscript() -> Result<()> {
  let input = r#"Einstein's equation is E=mc^2^.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "Einstein's equation is E=mc", Element::Text),
    expected_styled(input, "^2^", "superscript", "2"),
    expected_piece(input, ".", Element::Text),
  ])]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Inline Formatting - Highlight/Mark
// --------------------------------------------------------------------------

#[test]
fn parse_highlight() -> Result<()> {
  let input = r#"This is #highlighted text# in a sentence.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "This is ", Element::Text),
    expected_styled(input, "#highlighted text#", "mark", "highlighted text"),
    expected_piece(input, " in a sentence.", Element::Text),
  ])]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Character Replacements
// --------------------------------------------------------------------------

#[test]
fn parse_character_replacements() -> Result<()> {
  let input = r#"Copyright (C) 2024

Arrows -> and <-

Ellipsis...

Em dash -- between words

Trademark(TM)
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "Copyright (C) 2024", vec![
      expected_piece(input, "Copyright ", Element::Text),
      expected_styled(input, "(C)", "replacement", "©"),
      expected_piece(input, " 2024", Element::Text),
    ]),
    expected_inline_paragraph(input, "Arrows -> and <-", vec![
      expected_piece(input, "Arrows ", Element::Text),
      expected_styled(input, "->", "replacement", "→"),
      expected_piece(input, " and ", Element::Text),
      expected_styled(input, "<-", "replacement", "←"),
    ]),
    expected_inline_paragraph(input, "Ellipsis...", vec![
      expected_piece(input, "Ellipsis", Element::Text),
      expected_styled(input, "...", "replacement", "…"),
    ]),
    expected_inline_paragraph(input, "Em dash -- between words", vec![
      expected_piece(input, "Em dash ", Element::Text),
      expected_styled(input, "--", "replacement", "—"),
      expected_piece(input, " between words", Element::Text),
    ]),
    expected_inline_paragraph(input, "Trademark(TM)", vec![
      expected_piece(input, "Trademark", Element::Text),
      expected_styled(input, "(TM)", "replacement", "™"),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Hard Line Breaks
// --------------------------------------------------------------------------

#[test]
fn parse_hard_line_break() -> Result<()> {
  let input = r#"Line one +
Line two +
Line three
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "Line one", Element::Text),
    expected_piece(input, "+\n", Element::ExternalContent)
      .add_attribute(expected_attribute("kind", "line-break")),
    expected_piece(input, "Line two", Element::Text),
    expected_span(input, input.find("Line two +").unwrap() + "Line two ".len(), "+\n", Element::ExternalContent)
      .add_attribute(expected_attribute("kind", "line-break")),
    expected_piece(input, "Line three", Element::Text),
  ])]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Horizontal Rules
// --------------------------------------------------------------------------

#[test]
fn parse_horizontal_rule() -> Result<()> {
  let input = r#"Before the rule.

'''

After the rule.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_paragraph(input, "Before the rule."),
    expected_piece(input, "'''", Element::ExternalContent).add_attribute(expected_attribute("kind", "horizontal-rule")),
    expected_paragraph(input, "After the rule."),
  ]), ast);
  Ok(())
}

#[test]
fn parse_horizontal_rule_variants() -> Result<()> {
  let input = r#"---

- - -

***

* * *
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, ["---", "- - -", "***", "* * *"].iter().map(|rule| {
    expected_piece(input, rule, Element::ExternalContent).add_attribute(expected_attribute("kind", "horizontal-rule"))
  }).collect()), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Page Breaks
// --------------------------------------------------------------------------

#[test]
fn parse_page_break() -> Result<()> {
  let input = r#"Content on page one.

<<<

Content on page two.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_paragraph(input, "Content on page one."),
    expected_piece(input, "<<<", Element::ExternalContent).add_attribute(expected_attribute("kind", "page-break")),
    expected_paragraph(input, "Content on page two."),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Attribute References
// --------------------------------------------------------------------------

#[test]
fn parse_attribute_reference() -> Result<()> {
  let input = r#":author: John Doe
:version: 1.0

Written by {author}, version {version}.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, ":author: John Doe", Element::Attribute(expected_attribute("author", "John Doe"))),
    expected_piece(input, ":version: 1.0", Element::Attribute(expected_attribute("version", "1.0"))),
    expected_inline_paragraph(input, "Written by {author}, version {version}.", vec![
      expected_piece(input, "Written by ", Element::Text),
      expected_piece(input, "{author}", Element::Text).add_attribute(expected_attribute("value", "John Doe")),
      expected_piece(input, ", version ", Element::Text),
      expected_piece(input, "{version}", Element::Text).add_attribute(expected_attribute("value", "1.0")),
      expected_span(input, input.find("{version}.").unwrap() + "{version}".len(), ".", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

#[test]
fn parse_builtin_attributes() -> Result<()> {
  let input = r#"= Document Title

Document title is {doctitle}.

This document has {counter:mycounter} references.
And another {counter:mycounter}.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, "= Document Title", Element::Title { level: 1 })
      .add_attribute(expected_attribute("name", "Document Title")),
    expected_inline_paragraph(input, "Document title is {doctitle}.", vec![
      expected_piece(input, "Document title is ", Element::Text),
      expected_piece(input, "{doctitle}", Element::Text).add_attribute(expected_attribute("value", "Document Title")),
      expected_span(input, input.find("{doctitle}.").unwrap() + "{doctitle}".len(), ".", Element::Text),
    ]),
    expected_inline_paragraph(input, "This document has {counter:mycounter} references.\nAnd another {counter:mycounter}.", vec![
      expected_piece(input, "This document has ", Element::Text),
      expected_piece(input, "{counter:mycounter}", Element::Text).add_attribute(expected_attribute("value", "1")),
      expected_piece(input, " references.\nAnd another ", Element::Text),
      expected_span(input, input.rfind("{counter:mycounter}").unwrap(), "{counter:mycounter}", Element::Text)
        .add_attribute(expected_attribute("value", "2")),
      expected_span(input, input.len() - 2, ".", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Inline Images
// --------------------------------------------------------------------------

#[test]
fn parse_inline_image() -> Result<()> {
  let input = r#"This paragraph has an image:logo.png[Logo] inline.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "This paragraph has an ", Element::Text),
    expected_piece(input, "image:logo.png[Logo]", Element::Image)
      .add_attribute(expected_attribute("src", "logo.png"))
      .add_positional_attribute(AttributeValue::Ref("Logo")),
    expected_piece(input, " inline.", Element::Text),
  ])]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Numbered Lists
// --------------------------------------------------------------------------

#[test]
fn parse_numbered_list() -> Result<()> {
  let input = r#". First item
. Second item
. Third item
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_numbered_list(input, &[
    (". First item\n", "First item", 1),
    (". Second item\n", "Second item", 1),
    (". Third item\n", "Third item", 1),
  ])]), ast);
  Ok(())
}

#[test]
fn parse_nested_numbered_list() -> Result<()> {
  let input = r#". First level
.. Second level
... Third level
.. Back to second level
. Back to first level
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_numbered_list(input, &[
    (". First level\n", "First level", 1),
    (".. Second level\n", "Second level", 2),
    ("... Third level\n", "Third level", 3),
    (".. Back to second level\n", "Back to second level", 2),
    (". Back to first level\n", "Back to first level", 1),
  ])]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Description/Labeled Lists
// --------------------------------------------------------------------------

#[test]
fn parse_description_list() -> Result<()> {
  let input = r#"CPU:: Central Processing Unit
RAM:: Random Access Memory
GPU:: Graphics Processing Unit
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_description_list(input, &[
    ("CPU:: Central Processing Unit\n", "CPU", "Central Processing Unit"),
    ("RAM:: Random Access Memory\n", "RAM", "Random Access Memory"),
    ("GPU:: Graphics Processing Unit\n", "GPU", "Graphics Processing Unit"),
  ])]), ast);
  Ok(())
}

#[test]
fn parse_horizontal_description_list() -> Result<()> {
  let input = r#"[horizontal]
CPU:: Central Processing Unit
RAM:: Random Access Memory
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_description_list(input, &[
    ("CPU:: Central Processing Unit\n", "CPU", "Central Processing Unit"),
    ("RAM:: Random Access Memory\n", "RAM", "Random Access Memory"),
  ]).add_positional_attribute(AttributeValue::Ref("horizontal"))]), ast);
  Ok(())
}

#[test]
fn parse_qanda_list() -> Result<()> {
  let input = r#"[qanda]
What is AsciiDoc?::
  A lightweight markup language.
Why use it?::
  It's powerful and readable.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_description_list(input, &[
    ("What is AsciiDoc?::\n  A lightweight markup language.\n", "What is AsciiDoc?", "A lightweight markup language."),
    ("Why use it?::\n  It's powerful and readable.\n", "Why use it?", "It's powerful and readable."),
  ]).add_positional_attribute(AttributeValue::Ref("qanda"))]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Checklist Items
// --------------------------------------------------------------------------

#[test]
fn parse_checklist() -> Result<()> {
  let input = r#"* [*] Checked item
* [x] Also checked
* [ ] Unchecked item
* Normal item
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input, Element::List(ListType::Bullet))
      .add_child(expected_piece(input, "* [*] Checked item\n", Element::ListItem(1))
        .add_attribute(expected_attribute("checked", "true"))
        .add_child(expected_paragraph(input, "Checked item")))
      .add_child(expected_piece(input, "* [x] Also checked\n", Element::ListItem(1))
        .add_attribute(expected_attribute("checked", "true"))
        .add_child(expected_paragraph(input, "Also checked")))
      .add_child(expected_piece(input, "* [ ] Unchecked item\n", Element::ListItem(1))
        .add_attribute(expected_attribute("checked", "false"))
        .add_child(expected_paragraph(input, "Unchecked item")))
      .add_child(expected_piece(input, "* Normal item\n", Element::ListItem(1))
        .add_child(expected_paragraph(input, "Normal item"))),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Advanced Table Features
// --------------------------------------------------------------------------

#[test]
fn parse_table_with_header() -> Result<()> {
  let input = r#"[cols="1,1,2", options="header"]
|===
|Column 1 |Column 2 |Column 3

|Cell 1.1
|Cell 1.2
|Cell 1.3

|Cell 2.1
|Cell 2.2
|Cell 2.3
|===
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::Table)
      .add_attribute(expected_attribute("cols", "1,1,2"))
      .add_attribute(expected_attribute("options", "header"))
      .add_child(expected_table_row(input, "|Column 1 |Column 2 |Column 3", &["Column 1", "Column 2", "Column 3"])
        .add_attribute(expected_attribute("section", "head")))
      .add_child(expected_table_row(input, "|Cell 1.1\n|Cell 1.2\n|Cell 1.3", &["Cell 1.1", "Cell 1.2", "Cell 1.3"]))
      .add_child(expected_table_row(input, "|Cell 2.1\n|Cell 2.2\n|Cell 2.3", &["Cell 2.1", "Cell 2.2", "Cell 2.3"])),
  ]), ast);
  Ok(())
}

#[test]
fn parse_table_with_colspan_rowspan() -> Result<()> {
  let input = r#"|===
|Cell 1.1 2+|Spans 2 columns
|Cell 2.1 |Cell 2.2 |Cell 2.3
.2+|Spans 2 rows |Cell 3.2 |Cell 3.3
|Cell 4.2 |Cell 4.3
|===
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::Table)
      .add_child(expected_cell_attribute(expected_table_row(input, "|Cell 1.1 2+|Spans 2 columns", &["Cell 1.1", "Spans 2 columns"]), 1, "colspan", "2"))
      .add_child(expected_table_row(input, "|Cell 2.1 |Cell 2.2 |Cell 2.3", &["Cell 2.1", "Cell 2.2", "Cell 2.3"]))
      .add_child(expected_cell_attribute(expected_table_row(input, ".2+|Spans 2 rows |Cell 3.2 |Cell 3.3", &["Spans 2 rows", "Cell 3.2", "Cell 3.3"]), 0, "rowspan", "2"))
      .add_child(expected_table_row(input, "|Cell 4.2 |Cell 4.3", &["Cell 4.2", "Cell 4.3"])),
  ]), ast);
  Ok(())
}

#[test]
fn parse_table_with_alignment() -> Result<()> {
  let input = r#"[cols="<,^,>"]
|===
|Left aligned |Center aligned |Right aligned
|A |B |C
|===
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::Table)
      .add_attribute(expected_attribute("cols", "<,^,>"))
      .add_child(expected_cell_attribute(expected_cell_attribute(expected_cell_attribute(
        expected_table_row(input, "|Left aligned |Center aligned |Right aligned", &["Left aligned", "Center aligned", "Right aligned"]),
        0, "halign", "left"), 1, "halign", "center"), 2, "halign", "right"))
      .add_child(expected_cell_attribute(expected_cell_attribute(expected_cell_attribute(
        expected_table_row(input, "|A |B |C", &["A", "B", "C"]),
        0, "halign", "left"), 1, "halign", "center"), 2, "halign", "right")),
  ]), ast);
  Ok(())
}

#[test]
fn parse_table_with_cell_styles() -> Result<()> {
  let input = r#"|===
|Normal |a|AsciiDoc content with *bold* |h|Header cell
|e|Emphasized |m|Monospaced |s|Strong
|===
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::Table)
      .add_child(expected_cell_attribute(expected_cell_attribute(
        expected_table_row(input, "|Normal |a|AsciiDoc content with *bold* |h|Header cell", &["Normal", "AsciiDoc content with *bold*", "Header cell"]),
        1, "style", "asciidoc"), 2, "style", "header"))
      .add_child(expected_cell_attribute(expected_cell_attribute(expected_cell_attribute(
        expected_table_row(input, "|e|Emphasized |m|Monospaced |s|Strong", &["Emphasized", "Monospaced", "Strong"]),
        0, "style", "emphasis"), 1, "style", "monospace"), 2, "style", "strong")),
  ]), ast);
  Ok(())
}

#[test]
fn parse_csv_table() -> Result<()> {
  let input = r#"[format="csv", options="header"]
|===
Name,Language,Repository
AsciiDoc,Python,asciidoc
AsciiDoctor,Ruby,asciidoctor
|===
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::Table)
      .add_attribute(expected_attribute("format", "csv"))
      .add_attribute(expected_attribute("options", "header"))
      .add_child(expected_table_row(input, "Name,Language,Repository", &["Name", "Language", "Repository"])
        .add_attribute(expected_attribute("section", "head")))
      .add_child(expected_table_row(input, "AsciiDoc,Python,asciidoc", &["AsciiDoc", "Python", "asciidoc"]))
      .add_child(expected_table_row(input, "AsciiDoctor,Ruby,asciidoctor", &["AsciiDoctor", "Ruby", "asciidoctor"])),
  ]), ast);
  Ok(())
}

#[test]
fn parse_table_with_caption() -> Result<()> {
  let input = r#".Table Caption
|===
|Cell 1 |Cell 2
|Cell 3 |Cell 4
|===
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::Table)
      .add_attribute(expected_attribute("title", "Table Caption"))
      .add_child(expected_table_row(input, "|Cell 1 |Cell 2", &["Cell 1", "Cell 2"]))
      .add_child(expected_table_row(input, "|Cell 3 |Cell 4", &["Cell 3", "Cell 4"])),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Macros - Video and Audio
// --------------------------------------------------------------------------

#[test]
fn parse_video_macro() -> Result<()> {
  let input = r#"video::video.mp4[width=640, start=60, options=autoplay]
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::ExternalContent)
      .add_attribute(expected_attribute("type", "video"))
      .add_attribute(expected_attribute("src", "video.mp4"))
      .add_attribute(expected_attribute("width", "640"))
      .add_attribute(expected_attribute("start", "60"))
      .add_attribute(expected_attribute("options", "autoplay")),
  ]), ast);
  Ok(())
}

#[test]
fn parse_audio_macro() -> Result<()> {
  let input = r#"audio::audio.mp3[options=autoplay]
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::ExternalContent)
      .add_attribute(expected_attribute("type", "audio"))
      .add_attribute(expected_attribute("src", "audio.mp3"))
      .add_attribute(expected_attribute("options", "autoplay")),
  ]), ast);
  Ok(())
}

#[test]
fn parse_youtube_video() -> Result<()> {
  let input = r#"video::rPQoq7ThGAU[youtube]
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, input.trim_end(), Element::ExternalContent)
      .add_attribute(expected_attribute("type", "video"))
      .add_attribute(expected_attribute("src", "rPQoq7ThGAU"))
      .add_positional_attribute(AttributeValue::Ref("youtube")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Macros - Keyboard, Button, Menu
// --------------------------------------------------------------------------

#[test]
fn parse_keyboard_macro() -> Result<()> {
  let input = r#"Press kbd:[Ctrl+Alt+Del] to restart.

Use kbd:[F11] for fullscreen.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "Press kbd:[Ctrl+Alt+Del] to restart.", vec![
      expected_piece(input, "Press ", Element::Text),
      expected_piece(input, "kbd:[Ctrl+Alt+Del]", Element::ExternalContent)
        .add_attribute(expected_attribute("type", "kbd"))
        .add_positional_attribute(AttributeValue::Ref("Ctrl+Alt+Del")),
      expected_piece(input, " to restart.", Element::Text),
    ]),
    expected_inline_paragraph(input, "Use kbd:[F11] for fullscreen.", vec![
      expected_piece(input, "Use ", Element::Text),
      expected_piece(input, "kbd:[F11]", Element::ExternalContent)
        .add_attribute(expected_attribute("type", "kbd"))
        .add_positional_attribute(AttributeValue::Ref("F11")),
      expected_piece(input, " for fullscreen.", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

#[test]
fn parse_button_macro() -> Result<()> {
  let input = r#"Click btn:[OK] to continue.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "Click ", Element::Text),
    expected_piece(input, "btn:[OK]", Element::ExternalContent)
      .add_attribute(expected_attribute("type", "btn"))
      .add_positional_attribute(AttributeValue::Ref("OK")),
    expected_piece(input, " to continue.", Element::Text),
  ])]), ast);
  Ok(())
}

#[test]
fn parse_menu_macro() -> Result<()> {
  let input = r#"Select menu:File[New > Document] to create a new file.

Or use menu:Edit[Copy].
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "Select menu:File[New > Document] to create a new file.", vec![
      expected_piece(input, "Select ", Element::Text),
      expected_piece(input, "menu:File[New > Document]", Element::ExternalContent)
        .add_attribute(expected_attribute("type", "menu"))
        .add_attribute(expected_attribute("target", "File"))
        .add_positional_attribute(AttributeValue::Ref("New > Document")),
      expected_piece(input, " to create a new file.", Element::Text),
    ]),
    expected_inline_paragraph(input, "Or use menu:Edit[Copy].", vec![
      expected_piece(input, "Or use ", Element::Text),
      expected_piece(input, "menu:Edit[Copy]", Element::ExternalContent)
        .add_attribute(expected_attribute("type", "menu"))
        .add_attribute(expected_attribute("target", "Edit"))
        .add_positional_attribute(AttributeValue::Ref("Copy")),
      expected_span(input, input.rfind('.').unwrap(), ".", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Icon Macro
// --------------------------------------------------------------------------

#[test]
fn parse_icon_macro() -> Result<()> {
  let input = r#"icon:heart[] I love AsciiDoc!

Click icon:download[] to download.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "icon:heart[] I love AsciiDoc!", vec![
      expected_piece(input, "icon:heart[]", Element::ExternalContent)
        .add_attribute(expected_attribute("type", "icon"))
        .add_attribute(expected_attribute("name", "heart")),
      expected_piece(input, " I love AsciiDoc!", Element::Text),
    ]),
    expected_inline_paragraph(input, "Click icon:download[] to download.", vec![
      expected_piece(input, "Click ", Element::Text),
      expected_piece(input, "icon:download[]", Element::ExternalContent)
        .add_attribute(expected_attribute("type", "icon"))
        .add_attribute(expected_attribute("name", "download")),
      expected_piece(input, " to download.", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Conditional Inclusion
// --------------------------------------------------------------------------

#[test]
fn parse_ifdef_directive() -> Result<()> {
  let input = r#":backend-html5:

ifdef::backend-html5[]
This is shown for HTML output.
endif::[]

ifndef::backend-pdf[]
This is shown for non-PDF output.
endif::[]
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, ":backend-html5:", Element::Attribute(expected_attribute("backend-html5", ""))),
    expected_paragraph(input, "This is shown for HTML output."),
    expected_paragraph(input, "This is shown for non-PDF output."),
  ]), ast);
  Ok(())
}

#[test]
fn parse_ifeval_directive() -> Result<()> {
  let input = r#":version: 2.5

ifeval::[{version} >= 2.0]
This feature is available in version 2.0+.
endif::[]
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, ":version: 2.5", Element::Attribute(expected_attribute("version", "2.5"))),
    expected_paragraph(input, "This feature is available in version 2.0+."),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Bibliography References
// --------------------------------------------------------------------------

#[test]
fn parse_bibliography() -> Result<()> {
  let input = r#"= Document Title

As mentioned in <<ref1>>, this is important.

[bibliography]
== References

- [[[ref1]]] Smith, John. _The Book_. 2020.
- [[[ref2]]] Doe, Jane. _Another Book_. 2021.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, "= Document Title", Element::Title { level: 1 })
      .add_attribute(expected_attribute("name", "Document Title")),
    expected_inline_paragraph(input, "As mentioned in <<ref1>>, this is important.", vec![
      expected_piece(input, "As mentioned in ", Element::Text),
      expected_piece(input, "<<ref1>>", Element::XRef).add_attribute(expected_attribute("id", "ref1")),
      expected_piece(input, ", this is important.", Element::Text),
    ]),
    expected_piece(input, "[bibliography]\n== References", Element::Title { level: 2 })
      .add_attribute(expected_attribute("name", "References"))
      .add_positional_attribute(AttributeValue::Ref("bibliography")),
    expected_piece(input, "- [[[ref1]]] Smith, John. _The Book_. 2020.\n- [[[ref2]]] Doe, Jane. _Another Book_. 2021.\n", Element::List(ListType::Bullet))
      .add_child(expected_piece(input, "- [[[ref1]]] Smith, John. _The Book_. 2020.\n", Element::ListItem(1))
        .add_attribute(expected_attribute("anchor", "ref1"))
        .add_child(expected_paragraph(input, "Smith, John. _The Book_. 2020.")))
      .add_child(expected_piece(input, "- [[[ref2]]] Doe, Jane. _Another Book_. 2021.\n", Element::ListItem(1))
        .add_attribute(expected_attribute("anchor", "ref2"))
        .add_child(expected_paragraph(input, "Doe, Jane. _Another Book_. 2021."))),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Unconstrained (Double) Formatting
// --------------------------------------------------------------------------

#[test]
fn parse_unconstrained_bold() -> Result<()> {
  let input = r#"Make part**ial**ly bold text.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "Make part", Element::Text),
    expected_styled(input, "**ial**", "strong", "ial"),
    expected_piece(input, "ly bold text.", Element::Text),
  ])]), ast);
  Ok(())
}

#[test]
fn parse_unconstrained_italic() -> Result<()> {
  let input = r#"Make part__ial__ly italic text.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "Make part", Element::Text),
    expected_styled(input, "__ial__", "emphasized", "ial"),
    expected_piece(input, "ly italic text.", Element::Text),
  ])]), ast);
  Ok(())
}

#[test]
fn parse_unconstrained_monospace() -> Result<()> {
  let input = r#"Show ``mono``spaced text.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![expected_inline_paragraph(input, input.trim_end(), vec![
    expected_piece(input, "Show ", Element::Text),
    expected_styled(input, "``mono``", "monospaced", "mono"),
    expected_piece(input, "spaced text.", Element::Text),
  ])]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Nested/Combined Formatting
// --------------------------------------------------------------------------

#[test]
fn parse_nested_formatting() -> Result<()> {
  let input = r#"This has *_bold italic_* text.

And this has _*italic bold*_ text.

And monospace with *bold* inside: `some *bold* code`.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "This has *_bold italic_* text.", vec![
      expected_piece(input, "This has ", Element::Text),
      expected_styled(input, "*_bold italic_*", "strong", "bold italic")
        .add_child(expected_styled(input, "_bold italic_", "emphasized", "bold italic")),
      expected_piece(input, " text.", Element::Text),
    ]),
    expected_inline_paragraph(input, "And this has _*italic bold*_ text.", vec![
      expected_piece(input, "And this has ", Element::Text),
      expected_styled(input, "_*italic bold*_", "emphasized", "italic bold")
        .add_child(expected_styled(input, "*italic bold*", "strong", "italic bold")),
      expected_span(input, input.find("_*italic bold*_ text.").unwrap() + "_*italic bold*_".len(), " text.", Element::Text),
    ]),
    expected_inline_paragraph(input, "And monospace with *bold* inside: `some *bold* code`.", vec![
      expected_piece(input, "And monospace with ", Element::Text),
      expected_styled(input, "*bold*", "strong", "bold"),
      expected_piece(input, " inside: ", Element::Text),
      expected_styled(input, "`some *bold* code`", "monospaced", "some *bold* code")
        .add_child(expected_span(input, input.find("`some *bold* code`").unwrap() + 1, "some ", Element::Text))
        .add_child(expected_span(input, input.rfind("*bold*").unwrap(), "*bold*", Element::Styled)
          .add_attribute(expected_attribute("style", "strong"))
          .add_attribute(Attribute { key: "content".to_string(), value: AttributeValue::String("bold".to_string()) }))
        .add_child(expected_piece(input, " code", Element::Text)),
      expected_span(input, input.rfind('.').unwrap(), ".", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Document Attributes
// --------------------------------------------------------------------------

#[test]
fn parse_document_attributes() -> Result<()> {
  let input = r#":toc:
:numbered:
:toclevels: 3
:imagesdir: ./images
:icons: font

= Document Title

Content here.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(AST {
    content: input,
    attributes: vec![
      expected_attribute("toc", ""), expected_attribute("numbered", ""),
      expected_attribute("toclevels", "3"), expected_attribute("imagesdir", "./images"),
      expected_attribute("icons", "font"),
    ],
    elements: vec![
      expected_piece(input, "= Document Title", Element::Title { level: 1 })
        .add_attribute(expected_attribute("name", "Document Title")),
      expected_paragraph(input, "Content here."),
    ],
  }, ast);
  Ok(())
}

#[test]
fn parse_unset_attribute() -> Result<()> {
  let input = r#":draft:

:!draft:

ifdef::draft[]
This won't be shown.
endif::[]
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, ":draft:", Element::Attribute(expected_attribute("draft", ""))),
    expected_piece(input, ":!draft:", Element::Attribute(expected_attribute("draft", "")))
      .add_attribute(expected_attribute("unset", "true")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Inter-document Cross-References
// --------------------------------------------------------------------------

#[test]
fn parse_interdocument_xref() -> Result<()> {
  let input = r#"See <<other.adoc#section,Section in Other Document>>.

Also check out <<../parent/doc.adoc#intro>>.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "See <<other.adoc#section,Section in Other Document>>.", vec![
      expected_piece(input, "See ", Element::Text),
      expected_piece(input, "<<other.adoc#section,Section in Other Document>>", Element::XRef)
        .add_attribute(expected_attribute("id", "other.adoc#section"))
        .add_positional_attribute(AttributeValue::Ref("Section in Other Document")),
      expected_span(input, input.find("<<other.adoc#section,Section in Other Document>>").unwrap() + "<<other.adoc#section,Section in Other Document>>".len(), ".", Element::Text),
    ]),
    expected_inline_paragraph(input, "Also check out <<../parent/doc.adoc#intro>>.", vec![
      expected_piece(input, "Also check out ", Element::Text),
      expected_piece(input, "<<../parent/doc.adoc#intro>>", Element::XRef)
        .add_attribute(expected_attribute("id", "../parent/doc.adoc#intro")),
      expected_span(input, input.rfind('.').unwrap(), ".", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Passthrough Inline
// --------------------------------------------------------------------------

#[test]
fn parse_inline_passthrough() -> Result<()> {
  let input = r#"Use +++<u>underline</u>+++ for HTML.

Or use $$<raw>content$$ for raw text.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "Use +++<u>underline</u>+++ for HTML.", vec![
      expected_piece(input, "Use ", Element::Text),
      expected_piece(input, "+++<u>underline</u>+++", Element::Styled)
        .add_attribute(expected_attribute("style", "passthrough"))
        .add_attribute(expected_attribute("content", "<u>underline</u>")),
      expected_piece(input, " for HTML.", Element::Text),
    ]),
    expected_inline_paragraph(input, "Or use $$<raw>content$$ for raw text.", vec![
      expected_piece(input, "Or use ", Element::Text),
      expected_piece(input, "$$<raw>content$$", Element::Styled)
        .add_attribute(expected_attribute("style", "passthrough"))
        .add_attribute(expected_attribute("content", "<raw>content")),
      expected_piece(input, " for raw text.", Element::Text),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Custom Roles/Styles
// --------------------------------------------------------------------------

#[test]
fn parse_custom_role() -> Result<()> {
  let input = r#"[.custom-class]#styled text#

[role="special"]
This paragraph has a role.
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "[.custom-class]#styled text#", vec![
      expected_styled(input, "[.custom-class]#styled text#", "mark", "styled text")
        .add_attribute(expected_attribute("role", "custom-class")),
    ]),
    expected_piece(input, "[role=\"special\"]\nThis paragraph has a role.", Element::Paragraph)
      .add_attribute(expected_attribute("role", "special"))
      .add_child(expected_piece(input, "This paragraph has a role.", Element::Text)),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Footnotes
// --------------------------------------------------------------------------

#[test]
fn parse_footnote() -> Result<()> {
  let input = r#"This has a footnotefootnote:[This is the footnote text.].

And another with a ref.footnoteref:[ref1,Reference footnote]

Later: footnoteref:[ref1]
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_inline_paragraph(input, "This has a footnotefootnote:[This is the footnote text.].", vec![
      expected_piece(input, "This has a footnote", Element::Text),
      expected_piece(input, "footnote:[This is the footnote text.]", Element::Footnote)
        .add_attribute(expected_attribute("content", "This is the footnote text.")),
      expected_span(input, input.find("footnote:[This is the footnote text.]").unwrap() + "footnote:[This is the footnote text.]".len(), ".", Element::Text),
    ]),
    expected_inline_paragraph(input, "And another with a ref.footnoteref:[ref1,Reference footnote]", vec![
      expected_piece(input, "And another with a ref.", Element::Text),
      expected_piece(input, "footnoteref:[ref1,Reference footnote]", Element::Footnote)
        .add_attribute(expected_attribute("id", "ref1"))
        .add_attribute(expected_attribute("content", "Reference footnote")),
    ]),
    expected_inline_paragraph(input, "Later: footnoteref:[ref1]", vec![
      expected_piece(input, "Later: ", Element::Text),
      expected_piece(input, "footnoteref:[ref1]", Element::Footnote)
        .add_attribute(expected_attribute("id", "ref1")),
    ]),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Title Levels
// --------------------------------------------------------------------------

#[test]
fn parse_all_setext_title_levels() -> Result<()> {
  let input = r#"Level 1
=======

Level 2
-------

Level 3
~~~~~~~

Level 4
^^^^^^^
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, "Level 1\n=======", Element::Title { level: 1 })
      .add_attribute(expected_attribute("name", "Level 1")),
    expected_piece(input, "Level 2\n-------", Element::Title { level: 2 })
      .add_attribute(expected_attribute("name", "Level 2")),
    expected_piece(input, "Level 3\n~~~~~~~", Element::Title { level: 3 })
      .add_attribute(expected_attribute("name", "Level 3")),
    expected_piece(input, "Level 4\n^^^^^^^", Element::Title { level: 4 })
      .add_attribute(expected_attribute("name", "Level 4")),
  ]), ast);
  Ok(())
}

#[test]
fn parse_all_atx_title_levels() -> Result<()> {
  let input = r#"= Level 1
== Level 2
=== Level 3
==== Level 4
===== Level 5
====== Level 6
"#;

  let reader = AsciidocReader::new();
  let opts = options::Opts::parse_from(vec![""].into_iter());
  let mut env = util::Env::Cache(util::Cache::new());
  let ast = reader.parse(input, &opts, &mut env)?;

  assert_eq!(expected_ast(input, vec![
    expected_piece(input, "= Level 1", Element::Title { level: 1 })
      .add_attribute(expected_attribute("name", "Level 1")),
    expected_piece(input, "== Level 2", Element::Title { level: 2 })
      .add_attribute(expected_attribute("name", "Level 2")),
    expected_piece(input, "=== Level 3", Element::Title { level: 3 })
      .add_attribute(expected_attribute("name", "Level 3")),
    expected_piece(input, "==== Level 4", Element::Title { level: 4 })
      .add_attribute(expected_attribute("name", "Level 4")),
    expected_piece(input, "===== Level 5", Element::Title { level: 5 })
      .add_attribute(expected_attribute("name", "Level 5")),
    expected_piece(input, "====== Level 6", Element::Title { level: 6 })
      .add_attribute(expected_attribute("name", "Level 6")),
  ]), ast);
  Ok(())
}

// --------------------------------------------------------------------------
// Helper functions
// --------------------------------------------------------------------------

// Build complete expected spans from the original input, including byte offsets
// and one-based line/column positions. No part of the parsed AST is used here.
fn expected_span<'a>(input: &'a str, start: usize, content: &'a str, element: Element<'a>) -> ElementSpan<'a> {
  assert_eq!(&input[start..start + content.len()], content);
  let position = |offset: usize| {
    let prefix = &input[..offset];
    (prefix.bytes().filter(|byte| *byte == b'\n').count() + 1,
     prefix.rsplit('\n').next().unwrap().chars().count() + 1)
  };
  let (start_line, start_col) = position(start);
  let (end_line, end_col) = position(start + content.len());
  ElementSpan {
    source: None, content, element, start, end: start + content.len(),
    start_line, start_col, end_line, end_col,
    children: vec![], positional_attributes: vec![], attributes: vec![],
  }
}

fn expected_piece<'a>(input: &'a str, content: &'a str, element: Element<'a>) -> ElementSpan<'a> {
  expected_span(input, input.find(content).expect("expected source text"), content, element)
}

fn expected_attribute<'a>(key: &str, value: &'a str) -> Attribute<'a> {
  Attribute { key: key.to_string(), value: AttributeValue::Ref(value) }
}

fn expected_ast<'a>(input: &'a str, elements: Vec<ElementSpan<'a>>) -> AST<'a> {
  AST { content: input, elements, attributes: vec![] }
}

fn expected_paragraph<'a>(input: &'a str, text: &'a str) -> ElementSpan<'a> {
  expected_piece(input, text, Element::Paragraph)
    .add_child(expected_piece(input, text, Element::Text))
}

fn expected_inline_paragraph<'a>(input: &'a str, text: &'a str, children: Vec<ElementSpan<'a>>) -> ElementSpan<'a> {
  let mut paragraph = expected_piece(input, text, Element::Paragraph);
  paragraph.children = children;
  paragraph
}

fn expected_styled<'a>(input: &'a str, source: &'a str, style: &'a str, content: &str) -> ElementSpan<'a> {
  expected_piece(input, source, Element::Styled)
    .add_attribute(expected_attribute("style", style))
    .add_attribute(Attribute { key: "content".to_string(), value: AttributeValue::String(content.to_string()) })
}

fn expected_numbered_list<'a>(input: &'a str, items: &[(&'a str, &'a str, u32)]) -> ElementSpan<'a> {
  let mut list = expected_piece(input, input, Element::List(ListType::Number));
  for &(source, text, level) in items {
    list = list.add_child(expected_piece(input, source, Element::ListItem(level))
      .add_child(expected_paragraph(input, text)));
  }
  list
}

fn expected_table_row<'a>(input: &'a str, source: &'a str, cells: &[&'a str]) -> ElementSpan<'a> {
  let row_start = input.find(source).unwrap();
  let mut row = expected_span(input, row_start, source, Element::TableRow);
  let mut next = row_start;
  for &text in cells {
    let start = input[next..row_start + source.len()].find(text).unwrap() + next;
    row = row.add_child(expected_span(input, start, text, Element::TableCell)
      .add_child(expected_span(input, start, text, Element::Paragraph)
        .add_child(expected_span(input, start, text, Element::Text))));
    next = start + text.len();
  }
  row
}

fn expected_cell_attribute<'a>(mut row: ElementSpan<'a>, cell: usize, key: &str, value: &'a str) -> ElementSpan<'a> {
  row.children[cell].attributes.push(expected_attribute(key, value));
  row
}

fn expected_description_list<'a>(input: &'a str, items: &[(&'a str, &'a str, &'a str)]) -> ElementSpan<'a> {
  let list_start = input.find(items[0].0).unwrap();
  let mut list = expected_span(input, list_start, &input[list_start..], Element::List(ListType::Bullet));
  for &(source, term, description) in items {
    list = list.add_child(expected_piece(input, source, Element::ListItem(1))
      .add_attribute(expected_attribute("term", term))
      .add_child(expected_paragraph(input, description)));
  }
  list
}

