use anyhow::anyhow;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ShadowHookError {
    #[error("Pending task")]
    PendingTask,
    #[error("Not initialized")]
    NotInitialized,
    #[error("Invalid argument")]
    InvalidArgument,
    #[error("Out of memory")]
    OutOfMemory,
    #[error("MProtect failed")]
    MProtectFailed,
    #[error("Write to arbitrary address crashed")]
    WriteToArbitraryAddressCrashed,
    #[error("Init errno mod failed")]
    InitErrnoModFailed,
    #[error("Init bytesig mod SIGSEGV failed")]
    InitBytesigModSigsegvFailed,
    #[error("Init bytesig mod SIGBUS failed")]
    InitBytesigModSigbusFailed,
    #[error("Duplicate intercept")]
    DuplicateIntercept,
    #[error("Init safe mod failed")]
    InitSafeModFailed,
    #[error("Init linker mod failed")]
    InitLinkerModFailed,
    #[error("Init hub mod failed")]
    InitHubModFailed,
    #[error("Create hub failed")]
    CreateHubFailed,
    #[error("Monitor dlopen failed")]
    MonitorDlopenFailed,
    #[error("Duplicate shared hook")]
    DuplicateSharedHook,
    #[error("Open ELF crashed")]
    OpenElfCrashed,
    #[error("Find symbol in ELF failed")]
    FindSymbolInElfFailed,
    #[error("Find symbol in ELF crashed")]
    FindSymbolInElfCrashed,
    #[error("Duplicate unique hook")]
    DuplicateUniqueHook,
    #[error("Dladdr crashed")]
    DladdrCrashed,
    #[error("Find dlinfo failed")]
    FindDlinfoFailed,
    #[error("Symbol size too small")]
    SymbolSizeTooSmall,
    #[error("Alloc enter failed")]
    AllocEnterFailed,
    #[error("Instruction rewrite crashed")]
    InstructionRewriteCrashed,
    #[error("Instruction rewrite failed")]
    InstructionRewriteFailed,
    #[error("Unop not found")]
    UnopNotFound,
    #[error("Verify original instruction crashed")]
    VerifyOriginalInstructionCrashed,
    #[error("Verify original instruction failed")]
    VerifyOriginalInstructionFailed,
    #[error("Verify exit instruction failed (deprecated)")]
    VerifyExitInstructionFailed,
    #[error("Verify exit instruction crashed (deprecated)")]
    VerifyExitInstructionCrashed,
    #[error("Unop on an error status task")]
    UnopOnErrorStatusTask,
    #[error("Unop on an unfinished task")]
    UnopOnUnfinishedTask,
    #[error("ELF with an unsupported architecture")]
    ElfArchMismatch,
    #[error("Linker with an unsupported architecture")]
    LinkerArchMismatch,
    #[error("Duplicate init fini callback")]
    DuplicateInitFiniCallback,
    #[error("Unregister not-existed init fini callback")]
    UnregisterNotExistedInitFiniCallback,
    #[error("Register callback not supported")]
    RegisterCallbackNotSupported,
    #[error("Init task mod failed")]
    InitTaskModFailed,
    #[error("Alloc island for exit failed")]
    AllocIslandForExitFailed,
    #[error("Alloc island for enter failed")]
    AllocIslandForEnterFailed,
    #[error("Alloc island for rewrite failed")]
    AllocIslandForRewriteFailed,
    #[error("Mode conflict")]
    ModeConflict,
    #[error("Duplicate multi hook")]
    DuplicateMultiHook,
    #[error("Disabled")]
    Disabled,
    #[error("Rust error: {0}")]
    RustError(anyhow::Error),
}

impl ShadowHookError {
    pub fn result(value: i32) -> Result<(), Self> {
        match value {
            0 => Ok(()),
            1 => Err(Self::PendingTask),
            2 => Err(Self::NotInitialized),
            3 => Err(Self::InvalidArgument),
            4 => Err(Self::OutOfMemory),
            5 => Err(Self::MProtectFailed),
            6 => Err(Self::WriteToArbitraryAddressCrashed),
            7 => Err(Self::InitErrnoModFailed),
            8 => Err(Self::InitBytesigModSigsegvFailed),
            9 => Err(Self::InitBytesigModSigbusFailed),
            10 => Err(Self::DuplicateIntercept),
            11 => Err(Self::InitSafeModFailed),
            12 => Err(Self::InitLinkerModFailed),
            13 => Err(Self::InitHubModFailed),
            14 => Err(Self::CreateHubFailed),
            15 => Err(Self::MonitorDlopenFailed),
            16 => Err(Self::DuplicateSharedHook),
            17 => Err(Self::OpenElfCrashed),
            18 => Err(Self::FindSymbolInElfFailed),
            19 => Err(Self::FindSymbolInElfCrashed),
            20 => Err(Self::DuplicateUniqueHook),
            21 => Err(Self::DladdrCrashed),
            22 => Err(Self::FindDlinfoFailed),
            23 => Err(Self::SymbolSizeTooSmall),
            24 => Err(Self::AllocEnterFailed),
            25 => Err(Self::InstructionRewriteCrashed),
            26 => Err(Self::InstructionRewriteFailed),
            27 => Err(Self::UnopNotFound),
            28 => Err(Self::VerifyOriginalInstructionCrashed),
            29 => Err(Self::VerifyOriginalInstructionFailed),
            30 => Err(Self::VerifyExitInstructionFailed),
            31 => Err(Self::VerifyExitInstructionCrashed),
            32 => Err(Self::UnopOnErrorStatusTask),
            33 => Err(Self::UnopOnUnfinishedTask),
            34 => Err(Self::ElfArchMismatch),
            35 => Err(Self::LinkerArchMismatch),
            36 => Err(Self::DuplicateInitFiniCallback),
            37 => Err(Self::UnregisterNotExistedInitFiniCallback),
            38 => Err(Self::RegisterCallbackNotSupported),
            39 => Err(Self::InitTaskModFailed),
            40 => Err(Self::AllocIslandForExitFailed),
            41 => Err(Self::AllocIslandForEnterFailed),
            42 => Err(Self::AllocIslandForRewriteFailed),
            43 => Err(Self::ModeConflict),
            44 => Err(Self::DuplicateMultiHook),
            45 => Err(Self::Disabled),
            _ => Err(Self::RustError(anyhow!("unknown errno {value}"))),
        }
    }
}

impl From<anyhow::Error> for ShadowHookError {
    fn from(value: anyhow::Error) -> Self {
        Self::RustError(value.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings;
    use std::ffi::CStr;

    #[test]
    fn test_errno() {
        for i in 1..=45 {
            let error = ShadowHookError::result(i);

            assert!(error.is_err());

            let binding_msg = error.unwrap_err().to_string();

            let library_msg = unsafe { bindings::shadowhook_to_errmsg(i) };
            let library_msg = unsafe { CStr::from_ptr(library_msg).to_string_lossy() };

            assert!(
                binding_msg.contains(&library_msg.to_string()),
                "binding error message: {binding_msg}\nlibrary error message: {library_msg}"
            )
        }
    }
}
