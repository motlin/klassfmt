//! A2: core subset (package + class + data-type properties) formats to the
//! canonical style. Indentation is a tab per level (the default config).

/// Assert that `input` formats exactly to `expected`.
fn assert_formats(input: &str, expected: &str) {
	let got = klassfmt::format(input).expect("format should succeed");
	if got != expected {
		eprintln!("--- expected ---\n{expected}\n--- got ---\n{got}\n---");
	}
	assert_eq!(got, expected);
}

#[test]
fn formats_class_with_tab_indentation() {
	// Deliberately messy input: irregular spacing, spaces, no alignment, and
	// every modifier list out of its canonical order. Sorting is stable: repeated
	// modifiers are all kept, and equal ones keep their source order.
	let input = "package com.example\n\
                 class Person read(B) write read(A) versioned // why versioned\n\
                 systemTemporal {\n\
                 id:Long id /* generated */ key id;\n\
                 firstName :String?;\n\
                 lastName: String ?;\n\
                 boss(v: Integer[1..1] userId version id): Person[0..1] lastUpdatedBy createdBy { this.id == Person.id }\n\
                 friends: Person[0..*] private final version owned;\n\
                 }\n\
                 interface Named versioned audited { name: String private key; }\n";

	let expected = "package com.example\n\
                    \n\
                    class Person\n\
                    \tread(B)\n\
                    \tread(A)\n\
                    \twrite\n\
                    \tsystemTemporal\n\
                    \tversioned\n\
                    {\n\
                    \t// why versioned\n\
                    \tid: Long id id key;\n\
                    \t/* generated */\n\
                    \tfirstName: String?;\n\
                    \tlastName: String?;\n\
                    \tboss(v: Integer[1..1] id version userId): Person[0..1] createdBy lastUpdatedBy\n\
                    \t{\n\
                    \t\tthis.id == Person.id\n\
                    \t}\n\
                    \tfriends: Person[0..*] owned version final private;\n\
                    }\n\
                    \n\
                    interface Named\n\
                    \tversioned\n\
                    \taudited\n\
                    {\n\
                    \tname: String key private;\n\
                    }\n";
	assert_formats(input, expected);
}

#[test]
fn already_canonical_class_is_a_near_noop() {
	// Canonical style is single-space-after-name (no colon alignment) and tab
	// indentation; see the notes on MemberDoc::into_doc and print().
	let canonical = "package com.example\n\
                     \n\
                     class Person\n\
                     \tsystemTemporal\n\
                     {\n\
                     \tid: Long id key;\n\
                     \tfirstName: String?;\n\
                     }\n";
	assert_formats(canonical, canonical);
}

#[test]
fn formats_property_with_validation() {
	let input = "package p\nclass C { name : String minLength ( 1 ) maxLength(255); }\n";
	let expected = "package p\n\
                    \n\
                    class C\n\
                    {\n\
                    \tname: String minLength(1) maxLength(255);\n\
                    }\n";
	assert_formats(input, expected);
}

#[test]
fn preserves_comment_before_relationship_in_association() {
	// Regression: standalone comments between association ends and the
	// `relationship` clause were dropped because association_block bypassed
	// with_comments. A formatter must never delete comments.
	let input = "package p\n\
	             association Foo\n\
	             {\n\
	             source: A[1..1];\n\
	             target: B[0..*];\n\
	             // keep me\n\
	             relationship this.id == B.id\n\
	             }\n";
	let expected = "package p\n\
	                \n\
	                association Foo\n\
	                {\n\
	                \tsource: A[1..1];\n\
	                \ttarget: B[0..*];\n\
	                \n\
	                \t// keep me\n\
	                \trelationship this.id == B.id\n\
	                }\n";
	assert_formats(input, expected);
}

#[test]
fn preserves_comments_inside_service_blocks() {
	// Regression: comments before a service clause (multiplicity/criteria) and
	// before a url declaration were dropped because service_block and
	// service_group_block bypassed with_comments.
	let input = "package p\n\
	             service R on C\n\
	             {\n\
	             // note before url\n\
	             /example\n\
	             GET\n\
	             {\n\
	             // note before multiplicity\n\
	             multiplicity: one;\n\
	             criteria: this.id == id;\n\
	             }\n\
	             }\n";
	let got = klassfmt::format(input).expect("format");
	assert!(
		got.contains("// note before url"),
		"url-leading comment dropped:\n{got}"
	);
	assert!(
		got.contains("// note before multiplicity"),
		"clause-leading comment dropped:\n{got}"
	);
}

#[test]
fn wrapping_is_unconditional_not_width_based() {
	// Guard against reintroducing width-sensitive layout. Both constructs below
	// are far shorter than any plausible print width, and both must still break:
	// a criteria chain puts each operand on its own line, and a multi-path
	// orderBy puts each path on its own line. Formatting must be a function of
	// structure alone so an edit on one line cannot reflow its neighbours.
	let input = "package p\n\
	             association A\n\
	             {\n\
	             one: C[1..1];\n\
	             many: C[0..*]\n\
	             orderBy: this.a, this.b;\n\
	             relationship this.x == C.x && this.y == C.y\n\
	             }\n";
	let expected = "package p\n\
	                \n\
	                association A\n\
	                {\n\
	                \tone: C[1..1];\n\
	                \tmany: C[0..*]\n\
	                \t\torderBy: this.a,\n\
	                \t\tthis.b;\n\
	                \n\
	                \trelationship this.x == C.x\n\
	                \t\t&& this.y == C.y\n\
	                }\n";
	assert_formats(input, expected);
}

#[test]
fn use_tabs_false_indents_with_spaces() {
	use klassfmt::Config;
	let input = "package p\nclass C{id:Long key;}\n";
	let expected = "package p\n\nclass C\n{\n    id: Long key;\n}\n";
	let got = klassfmt::format_with_config(
		input,
		Config {
			use_tabs: false,
			..Config::default()
		},
	)
	.expect("format");
	assert_eq!(got, expected);
}
