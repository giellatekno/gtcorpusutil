//! The `<header>` of a corpus document (converted and analysed), as types.
//!
//! **These types are written to correspond to the DTD in CorpusTools,
//! `src/corpustools/dtd/corpus.dtd` (github.com/divvun/CorpusTools), as of
//! commit 88a7ffd9: the `header` element and everything inside it. If the
//! DTD changes, this module must be changed to match.**
//!
//! [`Header::parse`] checks what the DTD says about the header: which
//! elements there are, in which order, how many of each, which attributes
//! they have (required ones, and the allowed values of the enumerated
//! ones), and that the text-only elements have only text. A header that
//! doesn't follow the DTD is an error ([`HeaderError`]): the file is broken.
//!
//! What the DTD can't say is that a value isn't empty: `<title/>`,
//! `firstname=""` and `<year>unknown</year>` are all valid. So the values
//! are kept as they are in the file (not trimmed), and it is up to the user
//! to decide what empty means.
//!
//! ```not_rust
//! <header>
//!   <title>Sámi statistihkka 2018</title>
//!   <genre code="facta"/>
//!   <author>
//!     <person firstname="Anders" lastname="Sønstebø" sex="m" born="" nationality=""/>
//!   </author>
//!   <translated_from xml:lang="nob"/>
//!   <year>2018</year>
//!   <wordcount>803</wordcount>
//!   <conversion_status type="standard"/>
//!   <availability><free/></availability>
//!   <metadata><uncomplete/></metadata>
//! </header>
//! ```

use std::iter::Peekable;

use roxmltree::{ExpandedName, Node};

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// `<!ELEMENT header (title, genre+, author+, translator*, translated_from*,
/// year?, place?, publChannel?, collection?, wordcount?, conversion_status+,
/// availability?, submitter?, multilingual?, origFileName?, parallel_text*,
/// metadata, version?, orthography?, note?)>`
#[derive(Debug, Clone, PartialEq)]
pub struct Header {
    /// `<title>`. May be empty.
    pub title: String,
    /// `<genre>`, at least one.
    pub genres: Vec<Genre>,
    /// `<author>`, at least one.
    pub authors: Vec<Author>,
    /// `<translator>`
    pub translators: Vec<Author>,
    /// `<translated_from xml:lang="…"/>`: the languages the text was
    /// translated from.
    pub translated_from: Vec<LangRef>,
    /// `<year>`: free text (`2018`, but also `unknown`, `2003-2008`, …).
    pub year: Option<String>,
    /// `<place>`
    pub place: Option<String>,
    /// `<publChannel>`
    pub publ_channel: Option<PublChannel>,
    /// `<collection>`: the journal, book or collection the text is part of.
    pub collection: Option<String>,
    /// `<wordcount>`
    pub wordcount: Option<String>,
    /// `<conversion_status type="…"/>`, at least one.
    pub conversion_status: Vec<ConversionStatus>,
    /// `<availability>`
    pub availability: Option<Availability>,
    /// `<submitter>`
    pub submitter: Option<Submitter>,
    /// `<multilingual>`: the languages in the document (may be empty).
    pub multilingual: Option<Vec<LangRef>>,
    /// `<origFileName>`
    pub orig_file_name: Option<String>,
    /// `<parallel_text>`
    pub parallel_texts: Vec<ParallelText>,
    /// `<metadata>`: whether all the metadata is filled in.
    pub metadata: Metadata,
    /// `<version>`: the versions of the conversion tools.
    pub version: Option<String>,
    /// `<orthography>`
    pub orthography: Option<String>,
    /// `<note>`
    pub note: Option<String>,
}

/// `<genre scheme="…" code="…"/>`. Both attributes are optional in the DTD.
#[derive(Debug, Clone, PartialEq)]
pub struct Genre {
    pub scheme: Option<String>,
    pub code: Option<String>,
}

/// `<author>` and `<translator>`: `(person | unknown)`.
#[derive(Debug, Clone, PartialEq)]
pub enum Author {
    Person(Person),
    /// `<unknown/>`: not known, and said so on purpose.
    Unknown,
}

/// `<person firstname="…" lastname="…" born="…" sex="…" nationality="…"/>`.
/// firstname and lastname are required, but may be empty.
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    pub firstname: String,
    pub lastname: String,
    pub born: Option<String>,
    pub sex: Sex,
    pub nationality: Option<String>,
}

/// `sex (m|f|unknown) "unknown"`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sex {
    M,
    F,
    #[default]
    Unknown,
}

/// An element with only `%common.att;` (`id`, `xml:lang`): `translated_from`
/// and `language`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LangRef {
    pub id: Option<String>,
    pub lang: Option<String>,
}

/// `<publChannel>`: `(publication | unpublished)`.
#[derive(Debug, Clone, PartialEq)]
pub enum PublChannel {
    /// `<publication>`: `(publisher, ISSN?, ISBN?)`
    Publication {
        publisher: String,
        issn: Option<String>,
        isbn: Option<String>,
    },
    Unpublished,
}

/// `<conversion_status type="…"/>`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionStatus {
    Ocr,
    Goldstandard,
    Correct,
    CorrectNoGs,
    Image,
    Standard,
    Unsupported,
}

/// `<availability>`: `(free | license)`.
#[derive(Debug, Clone, PartialEq)]
pub enum Availability {
    Free,
    /// `<license type="standard|other" contract_id="…"/>`
    License {
        kind: LicenseType,
        contract_id: Option<String>,
    },
}

/// `type (standard|other) "standard"`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LicenseType {
    #[default]
    Standard,
    Other,
}

/// `<submitter name="…" email="…"/>`: who stored the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Submitter {
    pub name: String,
    pub email: String,
}

/// `<parallel_text location="…" xml:lang="…"/>`
#[derive(Debug, Clone, PartialEq)]
pub struct ParallelText {
    pub location: String,
    pub id: Option<String>,
    pub lang: Option<String>,
}

/// `<metadata>`: `(complete | uncomplete)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metadata {
    Complete,
    Uncomplete,
}

/// Why a header doesn't follow the DTD: where (the element) and what.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum HeaderError {
    #[error("not valid XML: {0}")]
    Xml(String),
    #[error("<{element}>: {problem}")]
    Invalid { element: String, problem: String },
}

impl Header {
    /// Parse a header given as XML text, with `<header>` as the root
    /// element (as in the analysed JSONL files).
    pub fn parse(xml: &str) -> Result<Self, HeaderError> {
        let doc = roxmltree::Document::parse(xml).map_err(|e| HeaderError::Xml(e.to_string()))?;
        Self::from_node(doc.root_element())
    }

    /// Read a `<header>` element, e.g. `ConvertedDocument::header()`.
    pub fn from_node(node: Node) -> Result<Self, HeaderError> {
        expect_name(node, "header")?;
        attrs(node, &[])?;
        let mut c = Children::new(node)?;
        let header = Header {
            title: c.one("title", text)?,
            genres: c.at_least_one("genre", genre)?,
            authors: c.at_least_one("author", author)?,
            translators: c.any("translator", author)?,
            translated_from: c.any("translated_from", lang_ref)?,
            year: c.optional("year", text)?,
            place: c.optional("place", text)?,
            publ_channel: c.optional("publChannel", publ_channel)?,
            collection: c.optional("collection", text)?,
            wordcount: c.optional("wordcount", text)?,
            conversion_status: c.at_least_one("conversion_status", conversion_status)?,
            availability: c.optional("availability", availability)?,
            submitter: c.optional("submitter", submitter)?,
            multilingual: c.optional("multilingual", multilingual)?,
            orig_file_name: c.optional("origFileName", text)?,
            parallel_texts: c.any("parallel_text", parallel_text)?,
            metadata: c.one("metadata", metadata)?,
            version: c.optional("version", text)?,
            orthography: c.optional("orthography", text)?,
            note: c.optional("note", text)?,
        };
        c.end()?;
        Ok(header)
    }
}

// --- the elements ----------------------------------------------------------

fn genre(node: Node) -> Result<Genre, HeaderError> {
    let a = attrs(node, &["scheme", "code"])?;
    empty(node)?;
    Ok(Genre {
        scheme: a.get("scheme"),
        code: a.get("code"),
    })
}

fn author(node: Node) -> Result<Author, HeaderError> {
    attrs(node, &[])?;
    let mut c = Children::new(node)?;
    let author = match c.peek_name() {
        Some("person") => Author::Person(c.one("person", person)?),
        Some("unknown") => c.one("unknown", |n| empty(n).map(|_| Author::Unknown))?,
        _ => return Err(invalid(node, "must have <person> or <unknown>")),
    };
    c.end()?;
    Ok(author)
}

fn person(node: Node) -> Result<Person, HeaderError> {
    let a = attrs(
        node,
        &["firstname", "lastname", "born", "sex", "nationality"],
    )?;
    empty(node)?;
    Ok(Person {
        firstname: a.required("firstname")?,
        lastname: a.required("lastname")?,
        born: a.get("born"),
        sex: match a.get("sex").as_deref() {
            None | Some("unknown") => Sex::Unknown,
            Some("m") => Sex::M,
            Some("f") => Sex::F,
            Some(other) => return Err(a.bad_value("sex", other)),
        },
        nationality: a.get("nationality"),
    })
}

fn lang_ref(node: Node) -> Result<LangRef, HeaderError> {
    let a = attrs(node, &["id", "xml:lang"])?;
    empty(node)?;
    Ok(LangRef {
        id: a.get("id"),
        lang: a.get("xml:lang"),
    })
}

fn publ_channel(node: Node) -> Result<PublChannel, HeaderError> {
    attrs(node, &[])?;
    let mut c = Children::new(node)?;
    let channel = match c.peek_name() {
        Some("publication") => c.one("publication", publication)?,
        Some("unpublished") => c.one("unpublished", |n| {
            empty(n).map(|_| PublChannel::Unpublished)
        })?,
        _ => return Err(invalid(node, "must have <publication> or <unpublished>")),
    };
    c.end()?;
    Ok(channel)
}

fn publication(node: Node) -> Result<PublChannel, HeaderError> {
    attrs(node, &[])?;
    let mut c = Children::new(node)?;
    let publication = PublChannel::Publication {
        publisher: c.one("publisher", text)?,
        issn: c.optional("ISSN", text)?,
        isbn: c.optional("ISBN", text)?,
    };
    c.end()?;
    Ok(publication)
}

fn conversion_status(node: Node) -> Result<ConversionStatus, HeaderError> {
    let a = attrs(node, &["type"])?;
    empty(node)?;
    Ok(match a.required("type")?.as_str() {
        "ocr" => ConversionStatus::Ocr,
        "goldstandard" => ConversionStatus::Goldstandard,
        "correct" => ConversionStatus::Correct,
        "correct-no-gs" => ConversionStatus::CorrectNoGs,
        "image" => ConversionStatus::Image,
        "standard" => ConversionStatus::Standard,
        "unsupported" => ConversionStatus::Unsupported,
        other => return Err(a.bad_value("type", other)),
    })
}

fn availability(node: Node) -> Result<Availability, HeaderError> {
    attrs(node, &[])?;
    let mut c = Children::new(node)?;
    let availability = match c.peek_name() {
        Some("free") => c.one("free", |n| empty(n).map(|_| Availability::Free))?,
        Some("license") => c.one("license", license)?,
        _ => return Err(invalid(node, "must have <free> or <license>")),
    };
    c.end()?;
    Ok(availability)
}

fn license(node: Node) -> Result<Availability, HeaderError> {
    let a = attrs(node, &["type", "contract_id"])?;
    empty(node)?;
    Ok(Availability::License {
        kind: match a.get("type").as_deref() {
            None | Some("standard") => LicenseType::Standard,
            Some("other") => LicenseType::Other,
            Some(other) => return Err(a.bad_value("type", other)),
        },
        contract_id: a.get("contract_id"),
    })
}

fn submitter(node: Node) -> Result<Submitter, HeaderError> {
    let a = attrs(node, &["name", "email"])?;
    empty(node)?;
    Ok(Submitter {
        name: a.required("name")?,
        email: a.required("email")?,
    })
}

fn multilingual(node: Node) -> Result<Vec<LangRef>, HeaderError> {
    attrs(node, &[])?;
    let mut c = Children::new(node)?;
    let languages = c.any("language", lang_ref)?;
    c.end()?;
    Ok(languages)
}

fn parallel_text(node: Node) -> Result<ParallelText, HeaderError> {
    let a = attrs(node, &["location", "id", "xml:lang"])?;
    empty(node)?;
    Ok(ParallelText {
        location: a.required("location")?,
        id: a.get("id"),
        lang: a.get("xml:lang"),
    })
}

fn metadata(node: Node) -> Result<Metadata, HeaderError> {
    attrs(node, &[])?;
    let mut c = Children::new(node)?;
    let metadata = match c.peek_name() {
        Some("complete") => c.one("complete", |n| empty(n).map(|_| Metadata::Complete))?,
        Some("uncomplete") => c.one("uncomplete", |n| empty(n).map(|_| Metadata::Uncomplete))?,
        _ => return Err(invalid(node, "must have <complete> or <uncomplete>")),
    };
    c.end()?;
    Ok(metadata)
}

// --- checking the content models ----------------------------------------------

fn invalid(node: Node, problem: impl Into<String>) -> HeaderError {
    HeaderError::Invalid {
        element: node.tag_name().name().to_string(),
        problem: problem.into(),
    }
}

fn expect_name(node: Node, name: &str) -> Result<(), HeaderError> {
    if node.tag_name().name() == name && node.tag_name().namespace().is_none() {
        Ok(())
    } else {
        Err(invalid(node, format!("expected <{name}>")))
    }
}

/// A `(#PCDATA)` element: its text, as it is (not trimmed).
fn text(node: Node) -> Result<String, HeaderError> {
    attrs(node, &[])?;
    if let Some(child) = node.children().find(|n| n.is_element()) {
        return Err(invalid(
            node,
            format!("only text allowed, found <{}>", child.tag_name().name()),
        ));
    }
    Ok(node.children().filter_map(|n| n.text()).collect())
}

/// An `EMPTY` element: no elements and no text in it.
fn empty(node: Node) -> Result<(), HeaderError> {
    if node
        .children()
        .any(|n| n.is_element() || (n.is_text() && !n.text().unwrap_or("").trim().is_empty()))
    {
        return Err(invalid(node, "must be empty"));
    }
    Ok(())
}

/// The attributes of an element, checked against the ones the DTD declares
/// for it. `xml:lang` stands for the attribute `lang` in the XML namespace.
struct Attrs<'n> {
    element: String,
    node: Node<'n, 'n>,
}

fn attr_name(a: &roxmltree::Attribute) -> String {
    match a.namespace() {
        Some(XML_NS) => format!("xml:{}", a.name()),
        Some(ns) => format!("{{{ns}}}{}", a.name()),
        None => a.name().to_string(),
    }
}

fn attrs<'n>(node: Node<'n, 'n>, allowed: &[&str]) -> Result<Attrs<'n>, HeaderError> {
    for a in node.attributes() {
        let name = attr_name(&a);
        if !allowed.contains(&name.as_str()) {
            return Err(invalid(node, format!("attribute '{name}' is not allowed")));
        }
    }
    Ok(Attrs {
        element: node.tag_name().name().to_string(),
        node,
    })
}

impl Attrs<'_> {
    fn get(&self, name: &str) -> Option<String> {
        let value = match name.strip_prefix("xml:") {
            Some(local) => self.node.attribute(ExpandedName::from((XML_NS, local))),
            None => self.node.attribute(name),
        };
        value.map(str::to_string)
    }

    fn required(&self, name: &str) -> Result<String, HeaderError> {
        self.get(name).ok_or_else(|| HeaderError::Invalid {
            element: self.element.clone(),
            problem: format!("required attribute '{name}' is missing"),
        })
    }

    fn bad_value(&self, name: &str, value: &str) -> HeaderError {
        HeaderError::Invalid {
            element: self.element.clone(),
            problem: format!("attribute '{name}' can't be '{value}'"),
        }
    }
}

/// The child elements of an element with element content, read in the
/// order of the DTD's sequence. Whitespace, comments and processing
/// instructions between them are allowed; other text is not.
struct Children<'n> {
    parent: Node<'n, 'n>,
    elements: Peekable<std::vec::IntoIter<Node<'n, 'n>>>,
}

impl<'n> Children<'n> {
    fn new(parent: Node<'n, 'n>) -> Result<Self, HeaderError> {
        if parent
            .children()
            .any(|n| n.is_text() && !n.text().unwrap_or("").trim().is_empty())
        {
            return Err(invalid(parent, "text is not allowed here, only elements"));
        }
        let elements: Vec<_> = parent.children().filter(|n| n.is_element()).collect();
        Ok(Self {
            parent,
            elements: elements.into_iter().peekable(),
        })
    }

    fn peek_name(&mut self) -> Option<&str> {
        self.elements.peek().map(|n| n.tag_name().name())
    }

    fn next_is(&mut self, name: &str) -> bool {
        self.elements
            .peek()
            .is_some_and(|n| n.tag_name().name() == name && n.tag_name().namespace().is_none())
    }

    /// `name?`
    fn optional<T>(
        &mut self,
        name: &str,
        read: impl Fn(Node<'n, 'n>) -> Result<T, HeaderError>,
    ) -> Result<Option<T>, HeaderError> {
        if self.next_is(name) {
            Ok(Some(read(self.elements.next().unwrap())?))
        } else {
            Ok(None)
        }
    }

    /// `name`
    fn one<T>(
        &mut self,
        name: &str,
        read: impl Fn(Node<'n, 'n>) -> Result<T, HeaderError>,
    ) -> Result<T, HeaderError> {
        match self.optional(name, read)? {
            Some(value) => Ok(value),
            None => Err(self.missing(name)),
        }
    }

    /// `name*`
    fn any<T>(
        &mut self,
        name: &str,
        read: impl Fn(Node<'n, 'n>) -> Result<T, HeaderError>,
    ) -> Result<Vec<T>, HeaderError> {
        let mut values = vec![];
        while self.next_is(name) {
            values.push(read(self.elements.next().unwrap())?);
        }
        Ok(values)
    }

    /// `name+`
    fn at_least_one<T>(
        &mut self,
        name: &str,
        read: impl Fn(Node<'n, 'n>) -> Result<T, HeaderError>,
    ) -> Result<Vec<T>, HeaderError> {
        let values = self.any(name, read)?;
        if values.is_empty() {
            return Err(self.missing(name));
        }
        Ok(values)
    }

    fn missing(&mut self, name: &str) -> HeaderError {
        let found = match self.peek_name() {
            Some(other) => format!("found <{other}>"),
            None => "found nothing".to_string(),
        };
        invalid(self.parent, format!("<{name}> is missing here ({found})"))
    }

    /// There must be nothing left: an element after the end of the
    /// sequence is unknown, or out of order.
    fn end(mut self) -> Result<(), HeaderError> {
        match self.elements.next() {
            None => Ok(()),
            Some(n) => Err(invalid(
                self.parent,
                format!(
                    "<{}> is not allowed here (unknown, repeated or out of order)",
                    n.tag_name().name()
                ),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = r#"<header>
        <title>Sámi statistihkka 2018</title>
        <genre code="facta"/>
        <author><person firstname="Alf" lastname="Nilsen" sex="m" born="" nationality="FI"/></author>
        <author><unknown/></author>
        <translator><unknown/></translator>
        <translated_from xml:lang="nob"/>
        <year>2018</year>
        <publChannel><publication><publisher>SSB</publisher><ISBN>123</ISBN></publication></publChannel>
        <wordcount>803</wordcount>
        <conversion_status type="correct-no-gs"/>
        <availability><license type="other" contract_id="7"/></availability>
        <submitter name="N" email="n@example.org"/>
        <multilingual><language xml:lang="nob"/><language xml:lang="sme"/></multilingual>
        <origFileName>x.pdf</origFileName>
        <parallel_text xml:lang="nob" location="x-nob.pdf"/>
        <metadata><complete/></metadata>
        <version>XSLtemplate $Revision$</version>
        <note>n</note>
    </header>"#;

    #[test]
    fn full_header() {
        let h = Header::parse(FULL).unwrap();
        assert_eq!(h.title, "Sámi statistihkka 2018");
        assert_eq!(h.genres[0].code.as_deref(), Some("facta"));
        assert_eq!(h.authors.len(), 2);
        let Author::Person(p) = &h.authors[0] else {
            panic!()
        };
        assert_eq!(
            (p.firstname.as_str(), p.sex, p.born.as_deref()),
            ("Alf", Sex::M, Some(""))
        );
        assert_eq!(h.authors[1], Author::Unknown);
        assert_eq!(h.translators, [Author::Unknown]);
        assert_eq!(h.translated_from[0].lang.as_deref(), Some("nob"));
        assert_eq!(h.year.as_deref(), Some("2018"));
        assert_eq!(
            h.publ_channel,
            Some(PublChannel::Publication {
                publisher: "SSB".into(),
                issn: None,
                isbn: Some("123".into())
            })
        );
        assert_eq!(h.conversion_status, [ConversionStatus::CorrectNoGs]);
        assert_eq!(
            h.availability,
            Some(Availability::License {
                kind: LicenseType::Other,
                contract_id: Some("7".into())
            })
        );
        assert_eq!(h.multilingual.as_ref().map(Vec::len), Some(2));
        assert_eq!(h.parallel_texts[0].location, "x-nob.pdf");
        assert_eq!(h.metadata, Metadata::Complete);
        assert_eq!(h.note.as_deref(), Some("n"));
    }

    #[test]
    fn minimal_header_and_empty_values() {
        let h = Header::parse(
            r#"<header><title/><genre/><author><person firstname="" lastname=""/></author>
               <conversion_status type="standard"/><metadata><uncomplete/></metadata></header>"#,
        )
        .unwrap();
        assert_eq!(h.title, "");
        assert_eq!(
            h.genres,
            [Genre {
                scheme: None,
                code: None
            }]
        );
        let Author::Person(p) = &h.authors[0] else {
            panic!()
        };
        assert_eq!(
            (p.firstname.as_str(), p.sex, p.nationality.as_deref()),
            ("", Sex::Unknown, None)
        );
        assert_eq!(h.year, None);
        assert_eq!(h.multilingual, None);
    }

    fn error(xml: &str) -> String {
        Header::parse(xml).unwrap_err().to_string()
    }

    const TAIL: &str = r#"<conversion_status type="standard"/><metadata><uncomplete/></metadata>"#;

    #[test]
    fn missing_required_elements() {
        assert_eq!(
            error(&format!(
                "<header><genre/><author><unknown/></author>{TAIL}</header>"
            )),
            "<header>: <title> is missing here (found <genre>)"
        );
        assert_eq!(
            error(
                r#"<header><title/><genre/><author><unknown/></author><conversion_status type="standard"/></header>"#
            ),
            "<header>: <metadata> is missing here (found nothing)"
        );
        assert_eq!(
            error(&format!("<header><title/><genre/>{TAIL}</header>")),
            "<header>: <author> is missing here (found <conversion_status>)"
        );
    }

    #[test]
    fn order_and_unknown_elements() {
        assert_eq!(
            error(&format!(
                "<header><title/><genre/><author><unknown/></author>{TAIL}<year>1</year></header>"
            )),
            "<header>: <year> is not allowed here (unknown, repeated or out of order)"
        );
        assert_eq!(
            error(&format!(
                "<header><title/><genre/><author><unknown/></author><foo/>{TAIL}</header>"
            )),
            "<header>: <conversion_status> is missing here (found <foo>)"
        );
        assert_eq!(
            error(&format!(
                "<header><title/><title/><genre/><author><unknown/></author>{TAIL}</header>"
            )),
            "<header>: <genre> is missing here (found <title>)"
        );
    }

    #[test]
    fn attributes() {
        let with_author =
            |a: &str| format!("<header><title/><genre/><author>{a}</author>{TAIL}</header>");
        assert_eq!(
            error(&with_author(r#"<person lastname="L"/>"#)),
            "<person>: required attribute 'firstname' is missing"
        );
        assert_eq!(
            error(&with_author(r#"<person firstname="" lastname="" sex=""/>"#)),
            "<person>: attribute 'sex' can't be ''"
        );
        assert_eq!(
            error(&with_author(
                r#"<person firstname="" lastname="" age="3"/>"#
            )),
            "<person>: attribute 'age' is not allowed"
        );
        assert_eq!(
            error(&with_author("")),
            "<author>: must have <person> or <unknown>"
        );
        assert_eq!(
            error(
                r#"<header><title/><genre/><author><unknown/></author><conversion_status type="x"/><metadata><complete/></metadata></header>"#
            ),
            "<conversion_status>: attribute 'type' can't be 'x'"
        );
    }

    #[test]
    fn text_and_empty_elements() {
        assert_eq!(
            error(&format!(
                "<header><title>a<em>b</em></title><genre/><author><unknown/></author>{TAIL}</header>"
            )),
            "<title>: only text allowed, found <em>"
        );
        assert_eq!(
            error(&format!(
                "<header><title/><genre>x</genre><author><unknown/></author>{TAIL}</header>"
            )),
            "<genre>: must be empty"
        );
        assert_eq!(
            error(&format!(
                "<header>x<title/><genre/><author><unknown/></author>{TAIL}</header>"
            )),
            "<header>: text is not allowed here, only elements"
        );
    }

    #[test]
    fn not_a_header() {
        assert!(matches!(
            Header::parse("<header><title>T</header>"),
            Err(HeaderError::Xml(_))
        ));
        assert_eq!(error("<document/>"), "<document>: expected <header>");
    }
}
