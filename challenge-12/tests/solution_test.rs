use std::error::Error;
use std::io::{self, Read, Write};
use std::num::{IntErrorKind, ParseIntError};

use challenge_12::{
    InvalidNumber, MissingField, ParseInt, Pipeline, PipelineError, Record, Required, Stage,
    StageError, Uppercase, error_chain,
};

const PEOPLE: &str = "\
id,name,email,age
1,alice,alice@example.com,030
2,bob,bob@example.com,25
";

fn record(pairs: &[(&str, &str)]) -> Record {
    Record {
        fields: pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
    }
}

/// Runs the pipeline on `input` and returns the result and everything written.
fn run(pipeline: &Pipeline, input: &str) -> (Result<usize, PipelineError>, String) {
    let mut output = Vec::new();
    let result = pipeline.run(input.as_bytes(), &mut output);
    (
        result,
        String::from_utf8(output).expect("output should be UTF-8"),
    )
}

/// Walks the `source()` chain looking for an error of type `T`, like Go's `errors.As`.
fn find_cause<'a, T: Error + 'static>(error: &'a (dyn Error + 'static)) -> Option<&'a T> {
    let mut current = Some(error);
    while let Some(error) = current {
        if let Some(found) = error.downcast_ref::<T>() {
            return Some(found);
        }
        current = error.source();
    }
    None
}

/// Appends a tag to the name field, so the tests can see the order stages ran in.
struct Tag(&'static str);

impl Stage for Tag {
    fn name(&self) -> String {
        format!("tag {}", self.0)
    }

    fn apply(&self, mut record: Record) -> Result<Record, StageError> {
        let tagged = format!("{}{}", record.get("name").unwrap_or_default(), self.0);
        record.set("name", tagged);
        Ok(record)
    }
}

struct BrokenReader;

impl Read for BrokenReader {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("connection reset"))
    }
}

struct FullDisk;

impl Write for FullDisk {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("destination is full"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn not_a_number() -> InvalidNumber {
    InvalidNumber {
        field: "age".to_string(),
        value: "abc".to_string(),
        source: "abc".parse::<i64>().unwrap_err(),
    }
}

#[test]
fn invalid_number_explains_itself_and_keeps_its_cause() {
    let error = not_a_number();

    assert_eq!(
        error.to_string(),
        r#"field `age` is not a whole number: "abc""#
    );
    let cause = error
        .source()
        .expect("InvalidNumber should expose its cause");
    assert_eq!(cause.to_string(), "invalid digit found in string");
    assert!(cause.downcast_ref::<ParseIntError>().is_some());
}

#[test]
fn error_chain_lists_every_message() {
    let error = PipelineError::Stage {
        line: 3,
        stage: "parse age".to_string(),
        source: Box::new(not_a_number()),
    };

    assert_eq!(
        error_chain(&error),
        [
            "line 3: stage `parse age` failed",
            r#"field `age` is not a whole number: "abc""#,
            "invalid digit found in string",
        ]
    );
}

#[test]
fn required_stage() {
    let present = record(&[("email", "a@b.c")]);
    assert_eq!(Required("email").apply(present.clone()).unwrap(), present);

    for missing in [
        record(&[("email", "")]),
        record(&[("email", "   ")]),
        record(&[("name", "alice")]),
    ] {
        let error = Required("email").apply(missing).unwrap_err();
        assert_eq!(
            error.downcast_ref::<MissingField>(),
            Some(&MissingField("email".to_string()))
        );
    }
}

#[test]
fn parse_int_writes_the_canonical_number() {
    for (raw, canonical) in [("030", "30"), (" 7 ", "7"), ("-12", "-12"), ("+5", "5")] {
        let parsed = ParseInt("age").apply(record(&[("age", raw)])).unwrap();
        assert_eq!(parsed.get("age"), Some(canonical), "parsing {raw:?}");
    }
}

#[test]
fn parse_int_rejects_what_isnt_a_number() {
    let error = ParseInt("age")
        .apply(record(&[("age", "abc")]))
        .unwrap_err();
    let invalid = error
        .downcast_ref::<InvalidNumber>()
        .expect("expected an InvalidNumber error");
    assert_eq!(
        (invalid.field.as_str(), invalid.value.as_str()),
        ("age", "abc")
    );
    assert_eq!(invalid.source.kind(), &IntErrorKind::InvalidDigit);

    let error = ParseInt("age").apply(record(&[("id", "1")])).unwrap_err();
    assert!(error.downcast_ref::<MissingField>().is_some());
}

#[test]
fn uppercase_stage() {
    let changed = Uppercase("name")
        .apply(record(&[("name", "ñandú"), ("id", "7")]))
        .unwrap();
    assert_eq!(changed, record(&[("name", "ÑANDÚ"), ("id", "7")]));

    let error = Uppercase("name").apply(record(&[("id", "7")])).unwrap_err();
    assert!(error.downcast_ref::<MissingField>().is_some());
}

#[test]
fn pipeline_without_stages_copies_the_records() {
    let (result, output) = run(&Pipeline::new(), PEOPLE);

    assert_eq!(result.unwrap(), 2);
    assert_eq!(output, PEOPLE);
}

#[test]
fn stages_run_in_the_order_they_were_added() {
    let pipeline = Pipeline::new().stage(Tag("-1")).stage(Tag("-2"));

    let (_, output) = run(&pipeline, "id,name\n7,ferris\n");

    assert_eq!(output, "id,name\n7,ferris-1-2\n");
}

#[test]
fn full_pipeline() {
    let pipeline = Pipeline::new()
        .stage(Required("email"))
        .stage(ParseInt("age"))
        .stage(Uppercase("name"));

    let (result, output) = run(&pipeline, PEOPLE);

    assert_eq!(result.unwrap(), 2);
    assert_eq!(
        output,
        "id,name,email,age\n1,ALICE,alice@example.com,30\n2,BOB,bob@example.com,25\n"
    );
}

#[test]
fn blank_lines_are_skipped_but_still_counted() {
    let (result, output) = run(&Pipeline::new(), "\nid,name\n\n1,a\n   \n2,b\n");
    assert_eq!(result.unwrap(), 2);
    assert_eq!(output, "id,name\n1,a\n2,b\n");

    let (result, _) = run(&Pipeline::new(), "id,name\n\n1,a\n2\n");
    assert!(
        matches!(
            result,
            Err(PipelineError::Parse {
                line: 4,
                expected: 2,
                found: 1
            })
        ),
        "got {result:?}"
    );
}

#[test]
fn input_without_a_header_is_empty() {
    for input in ["", "\n\n", "   \n"] {
        let (result, output) = run(&Pipeline::new(), input);
        assert!(
            matches!(result, Err(PipelineError::EmptyInput)),
            "input {input:?}"
        );
        assert_eq!(output, "");
    }
    assert_eq!(PipelineError::EmptyInput.to_string(), "input is empty");
}

#[test]
fn rows_with_the_wrong_number_of_fields() {
    let (result, _) = run(&Pipeline::new(), "id,name,email\n1,alice,a@x.dev\n2,bob\n");

    let error = result.unwrap_err();
    assert!(matches!(
        error,
        PipelineError::Parse {
            line: 3,
            expected: 3,
            found: 2
        }
    ));
    assert_eq!(error.to_string(), "line 3: expected 3 fields, found 2");
    assert!(error.source().is_none());
}

#[test]
fn stage_errors_say_where_they_happened() {
    let pipeline = Pipeline::new()
        .stage(Required("email"))
        .stage(ParseInt("age"));
    let input = "id,name,email,age\n1,alice,alice@example.com,30\n2,bob,bob@example.com,abc\n";

    let (result, _) = run(&pipeline, input);

    let error = result.unwrap_err();
    assert!(
        matches!(&error, PipelineError::Stage { line: 3, stage, .. } if stage == "parse age"),
        "got {error:?}"
    );
    assert_eq!(
        error_chain(&error),
        [
            "line 3: stage `parse age` failed",
            r#"field `age` is not a whole number: "abc""#,
            "invalid digit found in string",
        ]
    );
}

#[test]
fn nothing_is_written_when_a_record_fails() {
    let pipeline = Pipeline::new().stage(Required("email"));

    let (result, output) = run(&pipeline, "id,email\n1,a@x.dev\n2,\n3,c@x.dev\n");

    assert!(result.is_err());
    assert_eq!(
        output, "",
        "a failed run must not leave partial output behind"
    );
}

#[test]
fn read_errors_are_wrapped() {
    let error = Pipeline::new().run(BrokenReader, Vec::new()).unwrap_err();

    assert!(matches!(error, PipelineError::Read(_)), "got {error:?}");
    assert_eq!(
        error_chain(&error),
        ["failed to read input", "connection reset"]
    );
}

#[test]
fn invalid_utf8_is_a_read_error() {
    let error = Pipeline::new()
        .run(&[b'i', b'd', b'\n', 0xff, b'\n'][..], Vec::new())
        .unwrap_err();

    match error {
        PipelineError::Read(io) => assert_eq!(io.kind(), io::ErrorKind::InvalidData),
        other => panic!("expected a read error, got {other:?}"),
    }
}

#[test]
fn write_errors_are_wrapped() {
    let error = Pipeline::new()
        .run(PEOPLE.as_bytes(), FullDisk)
        .unwrap_err();

    assert!(matches!(error, PipelineError::Write(_)), "got {error:?}");
    assert_eq!(
        error_chain(&error),
        ["failed to write output", "destination is full"]
    );
}

#[test]
fn causes_can_be_found_anywhere_in_the_chain() {
    let pipeline = Pipeline::new().stage(ParseInt("age"));
    let (result, _) = run(&pipeline, "id,age\n1,12\n2,99999999999999999999\n");

    let error = result.unwrap_err();
    let parse_error =
        find_cause::<ParseIntError>(&error).expect("the ParseIntError should be in the chain");
    assert_eq!(parse_error.kind(), &IntErrorKind::PosOverflow);
    assert!(find_cause::<InvalidNumber>(&error).is_some());
    assert!(find_cause::<MissingField>(&error).is_none());
}
