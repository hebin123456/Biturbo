//! # Revision 头信息批量读取
//!
//! 提供 [`bt_get_revision_headers`] / [`bt_release_revision_headers`]：
//! 给定一组提交 OID，返回每个提交的作者（去重后单独存放）、时间戳、主题
//! 以及“是否有 body”标志，用于在 UI 中渲染提交列表行。

use crate::ffi::error::set_last_error_str;
use crate::ffi::types::BtOid;
use crate::ffi::winheap::{heap_alloc, heap_alloc_c_string, heap_free};
use crate::ffi::bt_stashes::BtIdentity;
use std::collections::HashMap;
use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::path::Path;

/// 单个 revision 的头信息。
///
/// # 字段
/// - `author_index`：在 [`BtRevisionHeaders::identities`] 中的下标。
/// - `author_time`：作者时间戳（Unix 秒）。
/// - `subject`：提交主题（NUL 终止 UTF-8）。
/// - `has_body`：非零表示该提交有非空 body。
///
/// # 内存所有权
/// `subject` 由 [`bt_release_revision_headers`] 与所在数组一并释放。
#[repr(C)]
pub struct BtRevisionHeader {
    pub author_index: i64,
    pub author_time: i64,
    pub subject: *mut c_char,
    pub has_body: u8,
}

/// revision 头信息批量结果。
///
/// # 字段
/// - `revisions` / `revisions_len` / `revisions_cap`：[`BtRevisionHeader`] 数组。
/// - `identities` / `identities_len` / `identities_cap`：去重后的
///   [`BtIdentity`] 数组，被 `author_index` 引用。
///
/// # 内存所有权
/// `revisions`、`identities` 数组及其中字符串均通过进程堆分配，
/// 必须用 [`bt_release_revision_headers`] 一次性释放。
#[repr(C)]
pub struct BtRevisionHeaders {
    pub revisions: *mut BtRevisionHeader,
    pub revisions_len: i64,
    pub revisions_cap: i64,
    pub identities: *mut BtIdentity,
    pub identities_len: i64,
    pub identities_cap: i64,
}

/// 批量读取给定 OID 列表的 revision 头信息。
///
/// # 参数
/// - `_working_dir_path`：保留参数，当前未使用。
/// - `git_dir_path`：仓库 `.git` 目录（NUL 终止 UTF-8）。
/// - `oids_ptr` / `oids_len`：待查询的 OID 数组；为 `null` 或 `len <= 0` 返回错误。
/// - `out_result`：输出 [`BtRevisionHeaders`]，调用前可未初始化。
///
/// # 返回值
/// - `0`：成功，每个输入 OID 对应一行。
/// - `1`：参数非法、提交缺失或仓库/内存错误，输出清空。
///
/// # 内存所有权
/// 输出的 `revisions` 与 `identities` 数组及其中字符串均通过进程堆分配，
/// 必须用 [`bt_release_revision_headers`] 释放。
#[no_mangle]
pub unsafe extern "C" fn bt_get_revision_headers(
    _working_dir_path: *const c_char,
    git_dir_path: *const c_char,
    oids_ptr: *const BtOid,
    oids_len: i64,
    out_result: *mut BtRevisionHeaders,
) -> c_int {
    if out_result.is_null() {
        set_last_error_str("invalid input");
        return 1;
    }

    unsafe {
        (*out_result).revisions = core::ptr::null_mut();
        (*out_result).revisions_len = 0;
        (*out_result).revisions_cap = 0;
        (*out_result).identities = core::ptr::null_mut();
        (*out_result).identities_len = 0;
        (*out_result).identities_cap = 0;
    }

    if git_dir_path.is_null() || oids_ptr.is_null() || oids_len <= 0
        || oids_len as u64 > (isize::MAX as usize / size_of::<BtRevisionHeader>()) as u64
    {
        set_last_error_str("invalid input");
        return 1;
    }
    let git_dir_bytes = unsafe { CStr::from_ptr(git_dir_path) }.to_bytes();
    let git_dir_str = match std::str::from_utf8(git_dir_bytes) {
        Ok(s) => s,
        Err(_) => {
            set_last_error_str("non-utf8 git_dir_path");
            return 1;
        }
    };
    let git_dir = Path::new(git_dir_str);

    let repo = match git2::Repository::open(git_dir) {
        Ok(r) => r,
        Err(e) => {
            set_last_error_str(&format!("failed to open repository: {e}"));
            return 1;
        }
    };

    let oids = unsafe { std::slice::from_raw_parts(oids_ptr, oids_len as usize) };

    // The caller associates each returned row with the OID at the same index.
    // Publish only initialized lengths so the normal release path can unwind
    // a failed lookup/allocation without leaking previously copied strings.
    let rows = unsafe { heap_alloc(oids.len() * size_of::<BtRevisionHeader>()) } as *mut BtRevisionHeader;
    if rows.is_null() {
        set_last_error_str("insufficient memory");
        return 1;
    }
    unsafe {
        (*out_result).revisions = rows;
        (*out_result).revisions_cap = oids_len;
    }
    let fail = move |message: &str| {
        unsafe { bt_release_revision_headers(out_result) };
        set_last_error_str(message);
        1
    };
    let mut identity_map = HashMap::<String, i64>::new();
    let mut identity_list = Vec::new();
    let mut key = String::new();

    for (i, oid) in oids.iter().enumerate() {
        let commit = match git2::Oid::from_bytes(&oid.to_bytes()).and_then(|id| repo.find_commit(id)) {
            Ok(c) => c,
            Err(e) => return fail(&format!("failed to read revision header at index {i}: {e}")),
        };

        let author = commit.author();
        let author_name = author.name().unwrap_or("");
        let author_email = author.email().unwrap_or("");
        let author_time = author.when().seconds();

        // Git signatures contain no embedded NUL. Reuse the lookup key for
        // repeated authors rather than allocating four strings for each row.
        key.clear();
        key.push_str(author_name);
        key.push('\0');
        key.push_str(author_email);
        let author_index = match identity_map.get(&key) {
            Some(&index) => index,
            None => {
                let index = identity_list.len() as i64;
                identity_map.insert(key.clone(), index);
                identity_list.push((author_name.to_owned(), author_email.to_owned()));
                index
            }
        };

        let subject = commit.summary().ok().flatten().unwrap_or("");
        let subject_ptr = unsafe { heap_alloc_c_string(subject) };

        if subject_ptr.is_null() {
            return fail("insufficient memory");
        }
        let body = commit.body().ok().flatten().unwrap_or("");
        let has_body = if body.trim().is_empty() { 0u8 } else { 1u8 };

        unsafe {
            rows.add(i).write(BtRevisionHeader {
                author_index,
                author_time,
                subject: subject_ptr,
                has_body,
            });
            (*out_result).revisions_len += 1;
        }
    }

    let identities = unsafe { heap_alloc(identity_list.len() * size_of::<BtIdentity>()) } as *mut BtIdentity;
    if identities.is_null() {
        return fail("insufficient memory");
    }
    unsafe {
        (*out_result).identities = identities;
        (*out_result).identities_cap = identity_list.len() as i64;
    }
    for (i, (name, email)) in identity_list.into_iter().enumerate() {
        unsafe {
            let name = heap_alloc_c_string(&name);
            let email = heap_alloc_c_string(&email);
            identities.add(i).write(BtIdentity { name, email });
            (*out_result).identities_len += 1;
            if name.is_null() || email.is_null() {
                return fail("insufficient memory");
            }
        }
    }

    0
}

/// 释放 [`bt_get_revision_headers`] 返回的 [`BtRevisionHeaders`]。
///
/// 会先释放每个 revision 的 `subject`、每个 identity 的 `name`/`email`，
/// 再释放 `revisions` 与 `identities` 数组本身。调用后结构体字段会被清零，
/// 重复释放安全。传入 `null` 安全。
///
/// # 内存所有权
/// 仅可释放由 [`bt_get_revision_headers`] 填充的结构。
#[no_mangle]
pub unsafe extern "C" fn bt_release_revision_headers(p: *mut BtRevisionHeaders) {
    if p.is_null() {
        return;
    }
    let revisions_ptr = std::ptr::replace(&mut (*p).revisions, core::ptr::null_mut());
    let revisions_len = (*p).revisions_len;
    let revisions_cap = (*p).revisions_cap;
    (*p).revisions_len = 0;
    (*p).revisions_cap = 0;

    let identities_ptr = std::ptr::replace(&mut (*p).identities, core::ptr::null_mut());
    let identities_len = (*p).identities_len;
    let identities_cap = (*p).identities_cap;
    (*p).identities_len = 0;
    (*p).identities_cap = 0;

    if !revisions_ptr.is_null() {
        for i in 0..revisions_len {
            let r = &mut *revisions_ptr.add(i as usize);
            let r_subject = std::ptr::replace(&mut r.subject, core::ptr::null_mut());
            if !r_subject.is_null() {
                heap_free(r_subject as _);
            }
        }
        if revisions_cap != 0 {
            heap_free(revisions_ptr as _);
        }
    }

    if !identities_ptr.is_null() {
        for i in 0..identities_len {
            let id = &mut *identities_ptr.add(i as usize);
            let id_name = std::ptr::replace(&mut id.name, core::ptr::null_mut());
            if !id_name.is_null() {
                heap_free(id_name as _);
            }
            let id_email = std::ptr::replace(&mut id.email, core::ptr::null_mut());
            if !id_email.is_null() {
                heap_free(id_email as _);
            }
        }
        if identities_cap != 0 {
            heap_free(identities_ptr as _);
        }
    }
}
