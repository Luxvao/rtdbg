use std::sync::PoisonError;

use imp_core::ImportSlot;
use thiserror::Error;

use crate::{api::Response, hook::HookId};

#[derive(Error, Debug)]
pub enum Error {
    #[error("{0}")]
    IOError(#[from] std::io::Error),
    #[error("{0}")]
    ParseIntError(#[from] std::num::ParseIntError),
    #[error("{0}")]
    SliceError(#[from] std::array::TryFromSliceError),
    #[error("{0}")]
    Utf8Error(#[from] std::string::FromUtf8Error),
    #[error("{0}")]
    RhaiParseError(#[from] rhai::ParseError),
    #[error("{0}")]
    SerdeJsonError(#[from] serde_json::Error),
    #[error("{0}")]
    EvalAltResult(#[from] Box<rhai::EvalAltResult>),
    #[error("{0}")]
    VarError(#[from] std::env::VarError),
    #[error("Received invalid permissions byte, {0}")]
    PermissionsError(String),
    #[error("Received invalid VMA map, {0}")]
    VmaError(String),
    #[error("Mutex poisoned")]
    MutexPoisoned,
    #[error(
        "Loading a CStr from a register is not possible. If you wish to load a CStr pointer to by a register, use a pointer"
    )]
    CannotLoadCStrFromRegister,
    #[error("Storing a CStr to a register is not possible")]
    CannotStoreCStrToRegister,
    #[error("The provided String is not a valid CString")]
    InvalidCString,
    #[error("No such script exists")]
    NoSuchScript,
    #[error("HookSpace is in a bad state")]
    HookSpaceBadState,
    #[error("Architecture associated with {0} is not recognised")]
    UnknownArchitecture(u64),
    #[error("Unable to allocate hook")]
    UnableToAllocateHook,
    #[error("Unable to free hook")]
    UnableToFreeHook,
    #[error("Unable to allocate page")]
    UnableToAllocatePage,
    #[error("Unable to deallocate page")]
    UnableToDeallocatePage,
    #[error("Unable to set page protections")]
    UnableToSetPageProtections,
    #[error("Page is not mapped")]
    PageNotMapped,
    #[error("Unable to patch {0:?} as it's already patched")]
    ImportAlreadyPatched(ImportSlot),
    #[error("Unable to unpatch {0:?} as it's not patched")]
    ImportNotPatched(ImportSlot),
    #[error("Slot {0:?} has changed while being patched")]
    SlotChanged(ImportSlot),
    #[error("Clearing the cache has failed")]
    IcacheFlushFailed,
    #[error("Hook {0:?} does not exist")]
    NoSuchHook(HookId),
    #[error("Unexpected response {0:?}")]
    UnexpectedResponse(Response),
    #[error("Operation timed out")]
    Timeout,
    #[error("Malformed instruction provided")]
    MalformedInstruction,
    #[error("Target PC is too far remote for a relocation")]
    RelocationTooFar,
    #[error("Tried to relocate an unknown opcode")]
    UnknownOpcode,
    #[error("Tried to cast Bits to an integer")]
    BitsCast,
    #[error("Cannot use relative addressing in a contextless Parameter")]
    RelativeButNoBase,
    #[error("Cannot use register addressing in a contextless Parameter")]
    RegisterButNoRegisterFile,
    #[error("You cannot have a ParameterValue::Bundle with ParameterLocation::Register")]
    RegisterLocationBundleNotPermitted,
}

impl<T> From<PoisonError<T>> for Error {
    fn from(_: PoisonError<T>) -> Self {
        Error::MutexPoisoned
    }
}
