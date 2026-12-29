use std::io::Write;
use std::vec::Vec;

use lazy_static::lazy_static;
use regex::{Captures, Regex};

use super::comments::Annotation;
use super::document::Attribute;
use super::document::Document;
use super::document::Method;
use super::Documents;

// todo: method return table values

fn link_type(typ: &str, docs: &Documents) -> String {
	// Some annotations already supply a Markdown link.
	if typ.contains("](") {
		return typ.to_string();
	}

	// Look up individual names in types such as array[TBRoleId] and HashMap<TBRoleId, TBRole>.
	lazy_static! {
		static ref TYPE_NAME: Regex = Regex::new(r"(\w+)\??").unwrap();
	}
	TYPE_NAME
		.replace_all(typ, |caps: &Captures| {
			let name = &caps[1];
			if docs.contains_key(name) {
				format!("[{}](./{}.md)", &caps[0], name)
			} else {
				caps[0].to_string()
			}
		})
		.into_owned()
}

fn generate_method_signature(name: &String, method: &Method) -> String {
	let params: String = method
		.params
		.iter()
		.map(|(param_name, _)| param_name.to_string())
		.collect::<Vec<String>>()
		.join(",");

	format!("{}({})", name, params)
}

pub fn write_annotation(
	stream: &mut Vec<u8>,
	annotation: &Annotation,
	param_name: Option<String>,
	docs: &Documents,
) {
	match annotation {
		Annotation::Param(val) => writeln!(
			stream,
			"- {} :: {} | {}",
			param_name.unwrap_or(val.param.to_string()),
			link_type(&val.typ, docs),
			val.desc
		)
		.unwrap(),
		Annotation::Table(val) => val
			.children
			.iter()
			.for_each(|child| write_annotation(stream, child, None, docs)),
		_ => {}
	}
}

fn write_returns(stream: &mut Vec<u8>, annotation: &Annotation, docs: &Documents) {
	match &annotation {
		super::comments::Annotation::Return(ret) => writeln!(
			stream,
			"- :: {} | {}\n",
			link_type(&ret.typ, docs),
			ret.desc
		)
		.unwrap(),
		super::comments::Annotation::ReturnParam(ret) => writeln!(
			stream,
			"- {} :: {} | {}\n",
			ret.param,
			link_type(&ret.typ, docs),
			ret.desc
		)
		.unwrap(),
		super::comments::Annotation::ReturnTable(ret) => {
			writeln!(
				stream,
				"- {} :: {} | {}\n",
				ret.param,
				link_type(&ret.typ, docs),
				ret.desc
			)
			.unwrap();

			ret.children
				.iter()
				.for_each(|child| write_returns(stream, child, docs));
		}
		_ => {}
	};
}

#[rustfmt::skip]
pub fn write_method(stream: &mut Vec<u8>, name: &String, method: &Method, docs: &Documents) {
	let returns = method.returns.typ();

	let method_sig = generate_method_signature(name, method);

	if let Some(typ) = &returns {
		writeln!(stream, "## {} -> {}\n", method_sig, link_type(typ, docs)).unwrap();
	} else {
		writeln!(stream, "## {}\n", method_sig).unwrap();
	}

	let desc: Vec<String> = method
		.desc
		.iter()
		.filter_map(|desc| match desc {
			super::comments::Annotation::Description(desc) => Some(desc.to_string()),
			_ => None,
		})
		.collect::<Vec<String>>();

	writeln!(stream, "{}\n", desc.join("\n")).unwrap();

	if method.params.len() > 0 {
		writeln!(stream, "### Params").unwrap();

		method.params.iter().for_each(|(param_name, param)| {
			write_annotation(stream, param, Some(param_name.to_string()), docs)
		})
	}

	writeln!(stream, "\n").unwrap();

	if returns.is_some() {
		writeln!(stream, "### Return Values").unwrap();
		write_returns(stream, &method.returns, docs);
	}
}

fn write_attribute(stream: &mut Vec<u8>, attribute: &Attribute, docs: &Documents) {
	let mut typ = attribute.typ.clone();
	if attribute.optional {
		typ.push('?');
	}
	writeln!(stream, "- {} :: {}", attribute.name, link_type(&typ, docs)).unwrap();
}

pub fn generate_markdown(doc: &Document, docs: &Documents) -> String {
	let mut stream = Vec::new();

	// let bytes = stream.into_inner().unwrap();
	// let string = String::from_utf8(bytes).unwrap();

	writeln!(&mut stream, "# {}\n", doc.title.title).unwrap();
	doc.title.note.iter().for_each(|note| {
		writeln!(&mut stream, "{}", note).unwrap();
	});

	if doc.attributes.len() > 0 {
		writeln!(&mut stream, "# Attributes").unwrap();

		doc.attributes
			.iter()
			.for_each(|attribute| write_attribute(&mut stream, attribute, docs));
	}

	if doc.methods.len() > 0 {
		writeln!(&mut stream, "# Methods\n").unwrap();

		doc.methods
			.iter()
			.for_each(|(name, method)| write_method(&mut stream, name, method, docs));
	}

	if doc.operators.len() > 0 {
		writeln!(&mut stream, "# Operators").unwrap();
	}

	if doc.requireable {
		writeln!(&mut stream, "# Requireable\n").unwrap();
		writeln!(
			&mut stream,
			"This module is requireable as `{}`.\n",
			doc.requireable_as.as_ref().unwrap(),
		)
		.unwrap();

		if doc.requireable_functions.len() > 0 {
			writeln!(&mut stream, "## Functions\n").unwrap();

			doc.requireable_functions
				.iter()
				.for_each(|(name, method)| write_method(&mut stream, name, method, docs));
		}
	}

	let string = String::from_utf8(stream).unwrap();

	string
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::luadoc::comments::parse_comment_line;

	#[test]
	fn links_only_documented_attribute_types() {
		let mut doc = Document::new();
		doc.title.note.push("See TBChannelId".into());
		for (name, typ, optional) in [
			("channel_id", "TBChannelId", false),
			("description", "&str", false),
			("emoji", "TBGuildWelcomeChannelEmoji", true),
		] {
			doc.attributes
				.push(Attribute { name: name.into(), typ: typ.into(), optional });
		}

		let mut docs = Documents::from([("TBChannelId".into(), Document::new())]);
		let md = generate_markdown(&doc, &docs);
		assert!(md.contains("- channel_id :: [TBChannelId](./TBChannelId.md)\n"));
		assert!(md.contains("- description :: &str\n"));
		assert!(md.contains("- emoji :: TBGuildWelcomeChannelEmoji?\n"));
		assert!(md.contains("See TBChannelId\n"));

		// A later macro invocation can introduce another target.
		docs.insert("TBGuildWelcomeChannelEmoji".into(), Document::new());
		let md = generate_markdown(&doc, &docs);
		assert!(md.contains(
			"- emoji :: [TBGuildWelcomeChannelEmoji?](./TBGuildWelcomeChannelEmoji.md)\n"
		));
	}

	#[test]
	fn links_method_types_without_rewriting_descriptions_or_existing_links() {
		let mut doc = Document::new();
		let annotations = [
			"@param {array[TBUser]} users A TBUser",
			"@param {[TBUser](TBUser.md)} owner A TBUser",
			"@return {TBUser} A TBUser",
		]
		.map(|line| parse_comment_line(&line.into()).unwrap());
		doc.methods
			.insert("find".into(), Method::from(&annotations.to_vec()));
		let docs = Documents::from([("TBUser".into(), Document::new())]);
		let md = generate_markdown(&doc, &docs);
		assert!(md.contains("## find(users,owner) -> [TBUser](./TBUser.md)\n"));
		assert!(md.contains("- users :: array[[TBUser](./TBUser.md)] | A TBUser\n"));
		assert!(md.contains("- owner :: [TBUser](TBUser.md) | A TBUser\n"));
		assert!(md.contains("- :: [TBUser](./TBUser.md) | A TBUser\n"));
	}

	#[test]
	fn matches_whole_type_names_in_a_map() {
		let docs = Documents::from([("TBRole".into(), Document::new())]);
		assert_eq!(
			link_type("HashMap<TBRoleId, TBRole>", &docs),
			"HashMap<TBRoleId, [TBRole](./TBRole.md)>"
		);
	}
}
