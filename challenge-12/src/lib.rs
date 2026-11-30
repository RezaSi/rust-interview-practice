use std::error::Error;
use std::fmt;
use std::io::{self, Read, Write};
use std::num::ParseIntError;

/// Any error a stage wants to report.
pub type StageError = Box<dyn Error + Send + Sync>;

/// One row of the input: field names paired with their values, in column order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub fields: Vec<(String, String)>,
}

impl Record {
    /// The value of a field, if the record has it.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.as_str())
    }

    /// Replaces the value of an existing field. Returns `false` if there's no such field.
    pub fn set(&mut self, name: &str, value: String) -> bool {
        match self.fields.iter_mut().find(|(field, _)| field == name) {
            Some((_, old)) => {
                *old = value;
                true
            }
            None => false,
        }
    }
}

/// One step of the pipeline: checks or changes a record.
pub trait Stage {
    /// A short name for error messages, like "required email".
    fn name(&self) -> String;
    fn apply(&self, record: Record) -> Result<Record, StageError>;
}

/// A required field is missing or empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingField(pub String);

impl fmt::Display for MissingField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "field `{}` is missing or empty", self.0)
    }
}

impl Error for MissingField {}

/// A field that should hold an integer doesn't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidNumber {
    pub field: String,
    pub value: String,
    pub source: ParseIntError,
}

impl fmt::Display for InvalidNumber {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("describe {self:?}")
    }
}

impl Error for InvalidNumber {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!("expose the cause of {self:?}")
    }
}

/// Everything that can stop the pipeline.
#[derive(Debug)]
pub enum PipelineError {
    /// The input couldn't be read (or isn't UTF-8).
    Read(io::Error),
    /// The input has no header line.
    EmptyInput,
    /// A row has the wrong number of fields. Lines are counted from 1, header included.
    Parse {
        line: usize,
        expected: usize,
        found: usize,
    },
    /// A stage rejected a record.
    Stage {
        line: usize,
        stage: String,
        source: StageError,
    },
    /// The output couldn't be written.
    Write(io::Error),
}

impl fmt::Display for PipelineError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("describe {self:?}")
    }
}

impl Error for PipelineError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!("expose the cause of {self:?}")
    }
}

/// The messages of `error` and every error in its `source()` chain, outermost first.
pub fn error_chain(_error: &dyn Error) -> Vec<String> {
    todo!("walk the source() chain")
}

/// Fails if the field is missing or empty.
pub struct Required(pub &'static str);

impl Stage for Required {
    fn name(&self) -> String {
        format!("required {}", self.0)
    }

    fn apply(&self, record: Record) -> Result<Record, StageError> {
        todo!("check that {} is present in {record:?}", self.0)
    }
}

/// Parses the field as an integer and writes it back in canonical form ("007" becomes "7").
pub struct ParseInt(pub &'static str);

impl Stage for ParseInt {
    fn name(&self) -> String {
        format!("parse {}", self.0)
    }

    fn apply(&self, record: Record) -> Result<Record, StageError> {
        todo!("parse {} in {record:?}", self.0)
    }
}

/// Uppercases the field.
pub struct Uppercase(pub &'static str);

impl Stage for Uppercase {
    fn name(&self) -> String {
        format!("uppercase {}", self.0)
    }

    fn apply(&self, record: Record) -> Result<Record, StageError> {
        todo!("uppercase {} in {record:?}", self.0)
    }
}

/// Reads CSV records, runs every stage on each one, and writes the result.
#[derive(Default)]
pub struct Pipeline {
    stages: Vec<Box<dyn Stage>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a stage. Stages run in the order they were added.
    pub fn stage(mut self, stage: impl Stage + 'static) -> Self {
        self.stages.push(Box::new(stage));
        self
    }

    /// Processes all of `input` and writes the records to `output`, all or
    /// nothing. Returns the number of records written.
    pub fn run(&self, _input: impl Read, _output: impl Write) -> Result<usize, PipelineError> {
        todo!("run {} stages", self.stages.len())
    }
}
