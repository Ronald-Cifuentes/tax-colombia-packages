pub const DECLARATION: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?>"#;

pub type Attribute<'a> = (&'a str, &'a str);

#[derive(Debug, Default)]
pub struct XmlWriter {
    out: String,
}

impl XmlWriter {
    #[must_use]
    pub fn document(root: &str, attributes: &[Attribute], body: impl FnOnce(&mut Self)) -> String {
        let mut writer = Self {
            out: String::from(DECLARATION),
        };
        writer.element(root, attributes, body);
        writer.out
    }

    pub fn element(&mut self, name: &str, attributes: &[Attribute], body: impl FnOnce(&mut Self)) {
        self.open(name, attributes);
        self.out.push('>');
        body(self);
        self.close(name);
    }

    pub fn leaf(&mut self, name: &str, attributes: &[Attribute], text: &str) {
        self.open(name, attributes);
        self.out.push('>');
        escape_into(&mut self.out, text, false);
        self.close(name);
    }

    pub fn cdata(&mut self, name: &str, content: &str) {
        self.open(name, &[]);
        self.out.push_str("><![CDATA[");
        self.out
            .push_str(&content.replace("]]>", "]]]]><![CDATA[>"));
        self.out.push_str("]]>");
        self.close(name);
    }

    pub fn empty(&mut self, name: &str, attributes: &[Attribute]) {
        self.open(name, attributes);
        self.out.push_str("/>");
    }

    fn open(&mut self, name: &str, attributes: &[Attribute]) {
        self.out.push('<');
        self.out.push_str(name);
        for (key, value) in attributes {
            self.out.push(' ');
            self.out.push_str(key);
            self.out.push_str("=\"");
            escape_into(&mut self.out, value, true);
            self.out.push('"');
        }
    }

    fn close(&mut self, name: &str) {
        self.out.push_str("</");
        self.out.push_str(name);
        self.out.push('>');
    }
}

fn escape_into(out: &mut String, value: &str, attribute: bool) {
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            '\t' if attribute => out.push_str("&#x9;"),
            '\n' if attribute => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            other => out.push(other),
        }
    }
}
