//! Regression tests for CQL parsing and Type-1 (RPN) query construction.

use z3950_rs::pdu::{make_type1_query, AttributeValue, Operand, Query, RpnStructure};
use z3950_rs::query_languages::{parse_cql_to_query, IntoQuery, QueryLanguage};

/// Extracts `(attributeType, attributeValue)` pairs from a Type-1 query.
fn attribute_pairs(query: &Query) -> Vec<(i64, i64)> {
    let Query::Type1(rpn) = query else {
        panic!("expected a Type-1 query, got {query:?}");
    };
    let RpnStructure::Op(Operand::AttributesPlusTerm(apt)) = &rpn.rpn else {
        panic!("expected an attributes-plus-term operand, got {:?}", rpn.rpn);
    };
    apt.attributes
        .0
        .iter()
        .map(|attr| {
            let ty: i64 = attr.attribute_type.clone().try_into().expect("attribute type fits i64");
            let AttributeValue::Numeric(value) = &attr.attribute_value;
            let value: i64 = value.clone().try_into().expect("attribute value fits i64");
            (ty, value)
        })
        .collect()
}

#[test]
fn not_equal_operator_is_parsed() {
    // Regression: "<>" used to be consumed as "<" followed by an unexpected ">".
    let query = parse_cql_to_query("title <> foo").expect("`<>` should parse");
    let pairs = attribute_pairs(&query);

    // Relation attribute (type 2) must be "not equal" (6).
    assert!(pairs.contains(&(2, 6)), "expected relation=6 in {pairs:?}");
    // Use attribute (type 1) must be title (4).
    assert!(pairs.contains(&(1, 4)), "expected use=4 in {pairs:?}");
}

#[test]
fn type1_query_uses_bib1_use_attribute() {
    // Regression: make_type1_query used to emit attributeType=4, attributeValue=1.
    let query = make_type1_query(4, "rust").expect("build query");
    assert_eq!(attribute_pairs(&query), vec![(1, 4)]);
}

#[test]
fn valid_cql_parses() {
    assert!(parse_cql_to_query("title = \"rust\" AND author = \"gray\"").is_ok());
    assert!(parse_cql_to_query("(title = rust OR title = cargo) AND subject = programming").is_ok());
}

#[test]
fn into_query_surfaces_parse_errors() {
    // Regression: parse failures used to be silently converted into a raw-term query.
    let result = QueryLanguage::CQL("title".to_string()).into_query();
    assert!(result.is_err(), "invalid CQL should surface an error");
}
