//! A flexible no_std library for sans-io processing

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod request;
pub use request::{Request, RequestProvider};

pub mod operation;
pub use operation::{Operation, OperationExt};

pub mod operation_iter;
pub use operation_iter::{OperationIter, OperationIterExt};

/// Re-exports extension traits anonymously.
pub mod prelude {
    pub use crate::OperationExt as _;
    pub use crate::OperationIterExt as _;
}

/// Result of a single tick of an Operation or OperationIter
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OperationResult<Output, Request> {
    /// Operation completed with some value
    Output(Output),
    /// Operation requires more data to proceed
    Request(Request),
}

impl<Output, Request> OperationResult<Output, Request> {
    /// Transform the Output of an OperationResult, passing any Requests through
    pub fn map_output<F, U>(self, cb: F) -> OperationResult<U, Request>
    where
        F: FnOnce(Output) -> U,
    {
        match self {
            Self::Output(o) => OperationResult::Output((cb)(o)),
            Self::Request(req) => OperationResult::Request(req),
        }
    }

    /// Transform the Request of an OperationResult, passing an Outputs through
    pub fn map_request<F, U>(self, cb: F) -> OperationResult<Output, U>
    where
        F: FnOnce(Request) -> U,
    {
        match self {
            Self::Output(o) => OperationResult::Output(o),
            Self::Request(req) => OperationResult::Request((cb)(req)),
        }
    }

    /// Extract the Output of this OperationResult, discarding any Request
    pub fn into_output(self) -> Option<Output> {
        match self {
            Self::Output(o) => Some(o),
            _ => None,
        }
    }

    /// Extract the Request of this OperationResult, discarding any Output
    pub fn into_request(self) -> Option<Request> {
        match self {
            Self::Request(req) => Some(req),
            _ => None,
        }
    }
}

impl<Output, Request> From<Result<Output, Request>> for OperationResult<Output, Request> {
    fn from(value: Result<Output, Request>) -> Self {
        match value {
            Ok(o) => Self::Output(o),
            Err(req) => Self::Request(req),
        }
    }
}

impl<Output, Request> From<OperationResult<Output, Request>> for Result<Output, Request> {
    fn from(value: OperationResult<Output, Request>) -> Self {
        match value {
            OperationResult::Output(o) => Ok(o),
            OperationResult::Request(req) => Err(req),
        }
    }
}
