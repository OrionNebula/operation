#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod request;
pub use request::{RequestProvider, Request};

pub mod operation;
pub use operation::{Operation, OperationExt};

pub mod operation_iter;
pub use operation_iter::{OperationIter, OperationIterExt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OperationResult<Output, Request> {
    /// Operation completed with some value
    Output(Output),
    /// Operation requires the specified sector to proceed
    Request(Request),
}

impl<Output, Request> OperationResult<Output, Request> {
    pub fn map_output<F, U>(self, cb: F) -> OperationResult<U, Request>
    where
        F: FnOnce(Output) -> U,
    {
        match self {
            Self::Output(o) => OperationResult::Output((cb)(o)),
            Self::Request(req) => OperationResult::Request(req),
        }
    }

    pub fn map_request<F, U>(self, cb: F) -> OperationResult<Output, U>
    where
        F: FnOnce(Request) -> U,
    {
        match self {
            Self::Output(o) => OperationResult::Output(o),
            Self::Request(req) => OperationResult::Request((cb)(req)),
        }
    }

    pub fn into_output(self) -> Option<Output> {
        Result::from(self).ok()
    }

    pub fn into_request(self) -> Option<Request> {
        Result::from(self).err()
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

