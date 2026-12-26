//! Package metadata from Cargo, and filling it into the packaging templates.
//!
//! Cargo.toml is the only place a package value is written.
//! [`PackageMeta::load`] reads the packaged crate's name, version,
//! description, license, homepage, repository and first author with
//! `cargo metadata`, plus its `[package.metadata.buffr]` table for what Cargo
//! has no field for. [`fill`] puts those values into a template's
//! `{PLACEHOLDER}`s, each escaped for the syntax around it, so a value holding
//! `&`, `|`, `\`, `/` or a quote cannot break the file it lands in.

use std::{
    env,
    path::Path,
    process::Command,
};

use anyhow::{
    Context,
    Result,
    anyhow,
    bail,
};
use serde::Deserialize;

/// The workspace member the release packages ship: the `buffr` supervisor,
/// the entry point every package installs.
pub const PACKAGE: &str = "buffr";

/// The values every package is described by, from the packaged crate's
/// `Cargo.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageMeta {
    pub name: String,
    pub version: String,
    /// One line, in Homebrew's `desc` style.
    pub description: String,
    /// An SPDX expression.
    pub license: String,
    pub homepage: String,
    pub repository: String,
    /// The first of Cargo's `authors`, as written: `Name <email>`.
    pub maintainer: String,
    pub maintainer_name: String,
    pub maintainer_email: String,
    /// `[package.metadata.buffr] long-description`: one paragraph.
    pub long_description: String,
    /// `[package.metadata.buffr] macos-minimum`, such as `13.0`.
    pub macos_minimum: String,
    /// Homebrew's symbol for `macos_minimum`'s major version.
    pub macos_codename: &'static str,
}

/// The parts of `cargo metadata --format-version 1` this reads.
#[derive(Deserialize)]
struct CargoMetadata {
    packages: Vec<CargoPackage>,
}

#[derive(Deserialize)]
struct CargoPackage {
    name: String,
    version: String,
    description: Option<String>,
    license: Option<String>,
    homepage: Option<String>,
    repository: Option<String>,
    authors: Vec<String>,
    /// `[package.metadata]`; `null` when the crate has none.
    metadata: Option<MetadataTables>,
}

/// `[package.metadata]`: other tools' tables are ignored.
#[derive(Deserialize)]
struct MetadataTables {
    buffr: Option<BuffrTable>,
}

/// `[package.metadata.buffr]`. An unknown key fails, so a typo is not
/// silently ignored.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct BuffrTable {
    long_description: String,
    macos_minimum: String,
}

impl PackageMeta {
    /// Runs `cargo metadata --no-deps` on the workspace and reads
    /// [`PACKAGE`] from it.
    pub fn load(workspace: &Path) -> Result<Self> {
        let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let output = Command::new(&cargo)
            .args(["metadata", "--no-deps", "--format-version", "1"])
            .arg("--manifest-path")
            .arg(workspace.join("Cargo.toml"))
            .output()
            .with_context(|| format!("spawning `{cargo} metadata`"))?;
        if !output.status.success() {
            bail!(
                "`cargo metadata` exited {:?}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Self::from_metadata_json(&output.stdout)
    }

    fn from_metadata_json(json: &[u8]) -> Result<Self> {
        let metadata: CargoMetadata =
            serde_json::from_slice(json).context("parsing `cargo metadata` output")?;
        let package = metadata
            .packages
            .into_iter()
            .find(|p| p.name == PACKAGE)
            .ok_or_else(|| anyhow!("`cargo metadata` lists no `{PACKAGE}` package"))?;

        let maintainer = package
            .authors
            .into_iter()
            .next()
            .ok_or_else(|| anyhow!("{PACKAGE}'s Cargo.toml has no `authors`"))?;
        let (maintainer_name, maintainer_email) = split_author(&maintainer).ok_or_else(|| {
            anyhow!("{PACKAGE}'s first author `{maintainer}` is not `Name <email>`")
        })?;
        let (maintainer_name, maintainer_email) =
            (maintainer_name.to_owned(), maintainer_email.to_owned());

        let table = package
            .metadata
            .and_then(|tables| tables.buffr)
            .ok_or_else(|| anyhow!("{PACKAGE}'s Cargo.toml has no [package.metadata.buffr]"))?;
        let macos_codename = macos_codename(&table.macos_minimum)?;

        Ok(Self {
            description: required(package.description, "description")?,
            license: required(package.license, "license")?,
            homepage: required(package.homepage, "homepage")?,
            repository: required(package.repository, "repository")?,
            long_description: required(
                Some(table.long_description),
                "package.metadata.buffr.long-description",
            )?,
            name: package.name,
            version: package.version,
            maintainer,
            maintainer_name,
            maintainer_email,
            macos_minimum: table.macos_minimum,
            macos_codename,
        })
    }

    /// Every value a template may hold, by placeholder name.
    pub fn values(&self) -> Values {
        Values::default()
            .with("NAME", &self.name)
            .with("VERSION", &self.version)
            .with("DESCRIPTION", &self.description)
            .with("LONG_DESCRIPTION", &self.long_description)
            .with("LICENSE", &self.license)
            .with("HOMEPAGE", &self.homepage)
            .with("REPOSITORY", &self.repository)
            .with("ISSUES", format!("{}/issues", self.repository))
            .with("MAINTAINER", &self.maintainer)
            .with("MAINTAINER_NAME", &self.maintainer_name)
            .with("MAINTAINER_EMAIL", &self.maintainer_email)
            .with("MACOS_MINIMUM", &self.macos_minimum)
            .with("MACOS_CODENAME", self.macos_codename)
    }
}

/// A value Cargo leaves unset fails, naming the key to add.
fn required(value: Option<String>, key: &str) -> Result<String> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => bail!("{PACKAGE}'s Cargo.toml sets no `{key}`"),
    }
}

/// Splits `Name <email>` into its name and email.
fn split_author(author: &str) -> Option<(&str, &str)> {
    let (name, rest) = author.split_once(" <")?;
    let email = rest.strip_suffix('>')?;
    let plain = !name.trim().is_empty() && !email.is_empty() && !email.contains(['<', '>']);
    plain.then_some((name.trim(), email))
}

/// Homebrew's symbol for a macOS version's major release, for the cask's
/// `depends_on macos:`.
fn macos_codename(version: &str) -> Result<&'static str> {
    let well_formed = version
        .split('.')
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    if !well_formed {
        bail!("macos-minimum `{version}` is not a version such as `13.0`");
    }
    Ok(match version.split('.').next().unwrap_or_default() {
        "11" => "big_sur",
        "12" => "monterey",
        "13" => "ventura",
        "14" => "sonoma",
        "15" => "sequoia",
        "26" => "tahoe",
        _ => bail!("macos-minimum `{version}` is a macOS release `macos_codename` does not know"),
    })
}

/// Placeholder names and their values, for [`fill`].
#[derive(Debug, Clone, Default)]
pub struct Values(Vec<(String, String)>);

impl Values {
    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.0.push((key.into(), value.into()));
        self
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// The syntax a template's placeholders sit in, which decides how a value
/// is escaped. Every syntax refuses a control character: package values
/// are one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Syntax {
    /// Written as is: Debian control fields, which have no escaping.
    Plain,
    /// An RPM spec, where `%` starts a macro.
    RpmSpec,
    /// Inside a double-quoted bash string (a PKGBUILD).
    ShellDoubleQuoted,
    /// Inside a double-quoted Ruby string (the Homebrew cask).
    RubyDoubleQuoted,
    /// Inside a JSON string (the Scoop manifest).
    JsonString,
    /// A whole YAML scalar, which the value replaces as a JSON string
    /// (snapcraft.yaml): no `: `, ` #` or leading `[` can cut it short.
    YamlScalar,
    /// XML text or an attribute value (the plists, AppStream).
    Xml,
    /// An attribute value in a WiX source: XML, and no `$(` or `!(`, which
    /// candle and light would expand as variables.
    Wix,
    /// A desktop entry value.
    DesktopEntry,
}

impl Syntax {
    fn escape(self, value: &str) -> Result<String> {
        if let Some(c) = value.chars().find(|c| c.is_control()) {
            bail!("{value:?} holds the control character {c:?}; package values are one line");
        }
        Ok(match self {
            Self::Plain => value.to_owned(),
            Self::RpmSpec => value.replace('%', "%%"),
            Self::ShellDoubleQuoted => backslash_before(value, &['\\', '"', '$', '`']),
            Self::RubyDoubleQuoted => ruby_double_quoted(value),
            Self::JsonString => {
                let quoted = serde_json::to_string(value)?;
                quoted[1..quoted.len() - 1].to_owned()
            }
            Self::YamlScalar => serde_json::to_string(value)?,
            Self::Xml => xml_escape(value),
            Self::Wix => {
                // candle expands `$(var.X)`, `$(env.X)` and `$(sys.X)`, and
                // light `!(loc.X)` and `!(bind.X)`, in every attribute, XML
                // escaping or not, and WiX documents no escape for either.
                if let Some(start) = ["$(", "!("].into_iter().find(|s| value.contains(s)) {
                    bail!("{value:?} holds `{start}`, which WiX would expand as a variable");
                }
                xml_escape(value)
            }
            Self::DesktopEntry => value.replace('\\', "\\\\"),
        })
    }
}

/// `value` escaped for XML text or an attribute value.
fn xml_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// `value` escaped for a double-quoted Ruby string: a backslash before `\`
/// and `"`, and before a `#` only where `{`, `@` or `$` follows, which is
/// where Ruby interpolates (rubocop's `Style/RedundantStringEscape`, run by
/// `brew style`, refuses any other `\#`).
fn ruby_double_quoted(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        let interpolates = c == '#' && matches!(chars.peek(), Some('{' | '@' | '$'));
        if c == '\\' || c == '"' || interpolates {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// `value` with a backslash before each of `special`.
fn backslash_before(value: &str, special: &[char]) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        if special.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The name of the placeholder `after_brace` starts with (the text after a
/// `{`): an upper-case letter, then upper-case letters, digits and `_`, up
/// to a `}`. `{version}`, `%{_datadir}` and JSON objects are not one.
fn placeholder_name(after_brace: &str) -> Option<&str> {
    let name = &after_brace[..after_brace.find('}')?];
    let mut bytes = name.bytes();
    let starts_upper = bytes.next().is_some_and(|b| b.is_ascii_uppercase());
    let rest_ok = bytes.all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    (starts_upper && rest_ok).then_some(name)
}

/// Whether `template` holds `{key}` as a placeholder.
pub fn holds_placeholder(template: &str, key: &str) -> bool {
    template.contains(&format!("{{{key}}}"))
}

/// Fills each `{PLACEHOLDER}` in `template` with its value from `values`,
/// escaped for `syntax`, in one pass: a value is never scanned again, so one
/// holding a `{NAME}` keeps it as written. `${NAME}` is shell, not a
/// placeholder. A placeholder with no value fails, and so does a key given
/// twice; a value the template does not use is fine.
pub fn fill(template: &str, syntax: Syntax, values: &Values) -> Result<String> {
    for (i, (key, _)) in values.0.iter().enumerate() {
        if values.0[..i].iter().any(|(k, _)| k == key) {
            bail!("the template value `{key}` is given twice");
        }
    }
    let mut out = String::with_capacity(template.len());
    // template[..copied] is in `out`; the next `{` is looked for from `search`.
    let mut copied = 0;
    let mut search = 0;
    while let Some(offset) = template[search..].find('{') {
        let open = search + offset;
        match placeholder_name(&template[open + 1..]) {
            Some(name) if !template[..open].ends_with('$') => {
                let value = values
                    .get(name)
                    .ok_or_else(|| anyhow!("no value for the template placeholder `{{{name}}}`"))?;
                out.push_str(&template[copied..open]);
                out.push_str(
                    &syntax
                        .escape(value)
                        .with_context(|| format!("filling `{{{name}}}`"))?,
                );
                copied = open + name.len() + 2;
                search = copied;
            }
            _ => search = open + 1,
        }
    }
    out.push_str(&template[copied..]);
    Ok(out)
}

#[cfg(test)]
impl PackageMeta {
    /// Values shaped like buffr's own, for tests of the renderers.
    pub(crate) fn sample() -> Self {
        Self {
            name: "buffr".into(),
            version: "1.2.3".into(),
            description: "Vim-inspired, GPU-accelerated web browser built on CEF".into(),
            license: "MIT".into(),
            homepage: "https://www.kryptic.sh/projects/buffr/".into(),
            repository: "https://github.com/kryptic-sh/buffr".into(),
            maintainer: "mxaddict <mxaddict@kryptic.sh>".into(),
            maintainer_name: "mxaddict".into(),
            maintainer_email: "mxaddict@kryptic.sh".into(),
            long_description: "buffr is a modal web browser.".into(),
            macos_minimum: "13.0".into(),
            macos_codename: "ventura",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character the escaping exists for.
    const NASTY: &str = r#"a & b | c \ d / e " f ' g $h `i` #{j} %k <l> ${m}"#;

    fn metadata_json(package: serde_json::Value) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({ "packages": [
            { "name": "xtask", "version": "1.2.3", "description": null, "license": null,
              "homepage": null, "repository": null, "authors": [],
              "metadata": { "cargo-machete": { "ignored": [] } } },
            package,
        ]}))
        .unwrap()
    }

    fn buffr_package() -> serde_json::Value {
        serde_json::json!({
            "name": "buffr",
            "version": "1.2.3",
            "description": "Vim-inspired, GPU-accelerated web browser built on CEF",
            "license": "MIT",
            "homepage": "https://www.kryptic.sh/projects/buffr/",
            "repository": "https://github.com/kryptic-sh/buffr",
            "authors": ["mxaddict <mxaddict@kryptic.sh>"],
            "metadata": { "buffr": {
                "long-description": "buffr is a modal web browser.",
                "macos-minimum": "13.0",
            }},
        })
    }

    #[test]
    fn reads_the_buffr_package() {
        let meta = PackageMeta::from_metadata_json(&metadata_json(buffr_package())).unwrap();
        assert_eq!(meta, PackageMeta::sample());
    }

    #[test]
    fn the_real_manifest_has_every_value() {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let meta = PackageMeta::load(workspace).unwrap();
        assert_eq!(meta.name, PACKAGE);
        // xtask inherits the workspace version, as `buffr` does.
        assert_eq!(meta.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn a_missing_value_names_its_key() {
        for (field, key) in [
            ("description", "`description`"),
            ("homepage", "`homepage`"),
            ("license", "`license`"),
            ("repository", "`repository`"),
        ] {
            let mut package = buffr_package();
            package[field] = serde_json::Value::Null;
            let err = PackageMeta::from_metadata_json(&metadata_json(package)).unwrap_err();
            assert!(err.to_string().contains(key), "{field}: {err}");
        }
    }

    #[test]
    fn the_buffr_table_is_required_and_checked() {
        let mut package = buffr_package();
        package["metadata"] = serde_json::Value::Null;
        let err = PackageMeta::from_metadata_json(&metadata_json(package)).unwrap_err();
        assert!(
            err.to_string().contains("[package.metadata.buffr]"),
            "{err}"
        );

        let mut package = buffr_package();
        package["metadata"]["buffr"]["long-descripton"] = "typo".into();
        assert!(PackageMeta::from_metadata_json(&metadata_json(package)).is_err());

        let mut package = buffr_package();
        package["metadata"]["buffr"]["macos-minimum"] = "99.0".into();
        let err = PackageMeta::from_metadata_json(&metadata_json(package)).unwrap_err();
        assert!(err.to_string().contains("99.0"), "{err}");
    }

    #[test]
    fn the_maintainer_is_name_and_email() {
        let mut package = buffr_package();
        package["authors"] = serde_json::json!(["mxaddict"]);
        let err = PackageMeta::from_metadata_json(&metadata_json(package)).unwrap_err();
        assert!(err.to_string().contains("Name <email>"), "{err}");
        assert_eq!(split_author("A B <a@b.c>"), Some(("A B", "a@b.c")));
        assert_eq!(split_author("<a@b.c>"), None);
        assert_eq!(split_author("A <a@b.c> x"), None);
    }

    #[test]
    fn macos_codenames() {
        assert_eq!(macos_codename("13.0").unwrap(), "ventura");
        assert_eq!(macos_codename("12").unwrap(), "monterey");
        assert!(macos_codename("12.x").is_err());
        assert!(macos_codename("10.15").is_err());
    }

    #[test]
    fn fill_replaces_placeholders_and_nothing_else() {
        let template = "{NAME} ${NAME} #{name} %{_datadir} { \"a\": {} } {Name} {NAME_2}\n";
        let values = Values::default()
            .with("NAME", "buffr")
            .with("NAME_2", "two");
        assert_eq!(
            fill(template, Syntax::Plain, &values).unwrap(),
            "buffr ${NAME} #{name} %{_datadir} { \"a\": {} } {Name} two\n"
        );
    }

    #[test]
    fn fill_does_not_rescan_a_value() {
        let values = Values::default().with("A", "{B}").with("B", "b");
        assert_eq!(fill("{A}{B}", Syntax::Plain, &values).unwrap(), "{B}b");
    }

    #[test]
    fn fill_refuses_a_placeholder_without_a_value() {
        let err = fill("x {MISSING} y", Syntax::Plain, &Values::default()).unwrap_err();
        assert!(err.to_string().contains("{MISSING}"), "{err}");
    }

    #[test]
    fn fill_refuses_a_key_given_twice() {
        let values = Values::default().with("A", "1").with("A", "2");
        assert!(fill("{A}", Syntax::Plain, &values).is_err());
    }

    #[test]
    fn every_syntax_refuses_a_newline() {
        let values = Values::default().with("A", "one\ntwo");
        for syntax in [
            Syntax::Plain,
            Syntax::RpmSpec,
            Syntax::ShellDoubleQuoted,
            Syntax::RubyDoubleQuoted,
            Syntax::JsonString,
            Syntax::YamlScalar,
            Syntax::Xml,
            Syntax::Wix,
            Syntax::DesktopEntry,
        ] {
            assert!(fill("{A}", syntax, &values).is_err(), "{syntax:?}");
        }
    }

    #[test]
    fn ruby_escapes_a_hash_only_where_it_interpolates() {
        let escaped = |value: &str| {
            fill(
                "{V}",
                Syntax::RubyDoubleQuoted,
                &Values::default().with("V", value),
            )
            .unwrap()
        };
        assert_eq!(escaped("#{a} #@b #$c"), r"\#{a} \#@b \#$c");
        assert_eq!(
            escaped("issue #12, C# and a trailing #"),
            "issue #12, C# and a trailing #"
        );
    }

    #[test]
    fn wix_refuses_a_preprocessor_variable() {
        for (value, start) in [("costs $(var.Price)", "$("), ("hi !(loc.Greeting)", "!(")] {
            let values = Values::default().with("V", value);
            let err = fill("{V}", Syntax::Wix, &values).unwrap_err();
            assert!(format!("{err:#}").contains(start), "{err:#}");
        }
        // A `$` or `!` alone is not one.
        let values = Values::default().with("V", "costs $5 (or so)!");
        assert_eq!(
            fill("{V}", Syntax::Wix, &values).unwrap(),
            "costs $5 (or so)!"
        );
    }

    #[test]
    fn escaping_per_syntax() {
        let values = Values::default().with("V", NASTY);
        let filled = |syntax| fill("{V}", syntax, &values).unwrap();
        assert_eq!(filled(Syntax::Plain), NASTY);
        assert_eq!(
            filled(Syntax::RpmSpec),
            r#"a & b | c \ d / e " f ' g $h `i` #{j} %%k <l> ${m}"#
        );
        assert_eq!(
            filled(Syntax::ShellDoubleQuoted),
            r#"a & b | c \\ d / e \" f ' g \$h \`i\` #{j} %k <l> \${m}"#
        );
        assert_eq!(
            filled(Syntax::RubyDoubleQuoted),
            r#"a & b | c \\ d / e \" f ' g $h `i` \#{j} %k <l> ${m}"#
        );
        assert_eq!(filled(Syntax::Wix), filled(Syntax::Xml));
        assert_eq!(
            filled(Syntax::Xml),
            "a &amp; b | c \\ d / e &quot; f &apos; g $h `i` #{j} %k &lt;l&gt; ${m}"
        );
        assert_eq!(
            filled(Syntax::DesktopEntry),
            r#"a & b | c \\ d / e " f ' g $h `i` #{j} %k <l> ${m}"#
        );
        // JSON and YAML: a JSON parser reads the value back unchanged.
        let json = fill(r#"{"v": "{V}"}"#, Syntax::JsonString, &values).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["v"], NASTY);
        let scalar = filled(Syntax::YamlScalar);
        assert_eq!(serde_json::from_str::<String>(&scalar).unwrap(), NASTY);
    }
}
