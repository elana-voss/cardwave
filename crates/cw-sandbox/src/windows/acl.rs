//! A folder's access list: who it lets in (`lets_in`, `any_entry`), and
//! letting a container or capability in (`let_in`).

use std::path::Path;
use std::ptr::{null, null_mut};

use anyhow::ensure;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW, SE_FILE_OBJECT, SetEntriesInAclW,
    SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_IS_WELL_KNOWN_GROUP, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, DACL_SECURITY_INFORMATION, EqualSid, GetAce, PSECURITY_DESCRIPTOR,
    PSID, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};

use super::{Capability, wide};

/// What every app is (`ALL APPLICATION PACKAGES`).
pub(super) const EVERY_APP: &str = "S-1-15-2-1";

/// An entry that lets a SID in (`ACCESS_ALLOWED_ACE_TYPE`).
const ALLOWED: u8 = 0;

/// Lets `sid` into `folder` and all it holds with `rights`, unless it is let in already.
pub(super) fn let_in(folder: &Path, sid: PSID, rights: u32) -> anyhow::Result<()> {
    let path = wide(folder);
    let mut old: *mut ACL = null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: the path ends in zero; what the calls hand back is freed
    // with `LocalFree`, as they say, and read only while it lives.
    unsafe {
        let read = GetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut old,
            null_mut(),
            &mut descriptor,
        );
        ensure!(
            read == 0,
            "the folder's access cannot be read (error {read})"
        );
        let access = EXPLICIT_ACCESS_W {
            grfAccessPermissions: rights,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
                ptstrName: sid.cast(),
                ..Default::default()
            },
        };
        let mut new: *mut ACL = null_mut();
        let merged = SetEntriesInAclW(1, &access, old, &mut new);
        let result = if merged != 0 {
            Err(anyhow::anyhow!(
                "the folder's access cannot be changed (error {merged})"
            ))
        } else if same(old, new) {
            Ok(())
        } else {
            // Windows hands the new entry down to all the folder holds.
            let set = SetNamedSecurityInfoW(
                path.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                new,
                null(),
            );
            match set {
                0 => Ok(()),
                _ => Err(anyhow::anyhow!(
                    "the folder's access cannot be set (error {set})"
                )),
            }
        };
        LocalFree(new.cast());
        LocalFree(descriptor);
        result
    }
}

/// Whether `folder`'s access list is none, letting all in, or has an entry
/// that lets a SID in and that `is` answers yes to, given its rights and SID.
pub(super) fn any_entry(folder: &Path, is: impl Fn(u32, PSID) -> bool) -> anyhow::Result<bool> {
    let path = wide(folder);
    let mut list: *mut ACL = null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: the path ends in zero; the list is read only while its
    // descriptor lives, which is freed with `LocalFree`, as the call says.
    unsafe {
        let read = GetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut list,
            null_mut(),
            &mut descriptor,
        );
        ensure!(
            read == 0,
            "the folder's access cannot be read (error {read})"
        );
        let mut found = list.is_null();
        for at in 0..if found { 0 } else { (*list).AceCount as u32 } {
            let mut entry: *mut std::ffi::c_void = null_mut();
            if GetAce(list, at, &mut entry) == 0 {
                continue;
            }
            let entry = entry.cast::<ACCESS_ALLOWED_ACE>();
            if (*entry).Header.AceType != ALLOWED {
                continue;
            }
            if is((*entry).Mask, (&raw mut (*entry).SidStart).cast()) {
                found = true;
                break;
            }
        }
        LocalFree(descriptor);
        Ok(found)
    }
}

/// Whether `folder`'s access list lets every app or `sid` in.
pub(super) fn lets_in(folder: &Path, sid: PSID) -> anyhow::Result<bool> {
    let every = Capability::of(EVERY_APP)?;
    // SAFETY: the SIDs are whole and live through the call.
    any_entry(folder, |_, whose| unsafe {
        EqualSid(whose, every.0) != 0 || EqualSid(whose, sid) != 0
    })
}

/// Whether two access lists are the same, byte for byte.
///
/// SAFETY: both point to a whole list or are null.
unsafe fn same(one: *const ACL, other: *const ACL) -> bool {
    if one.is_null() || other.is_null() {
        return one == other;
    }
    unsafe {
        let (a, b) = ((*one).AclSize as usize, (*other).AclSize as usize);
        a == b
            && std::slice::from_raw_parts(one.cast::<u8>(), a)
                == std::slice::from_raw_parts(other.cast::<u8>(), b)
    }
}
