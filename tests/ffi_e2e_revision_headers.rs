mod common;

use biturbo::ffi::bt_revision_headers::{
    bt_get_revision_headers, bt_release_revision_headers, BtRevisionHeaders,
};
use common::{git_oid_to_btoid, make_test_repo};
use std::ffi::CStr;
use std::ptr;

#[test]
fn missing_middle_commit_never_shifts_a_later_title_to_the_wrong_row() {
    let repo = make_test_repo();
    let first = repo.head_oid();
    repo.write_file("a", "one");
    let next = repo.commit_all("next");
    let oids = [first, git2::Oid::ZERO_SHA1, next].map(git_oid_to_btoid);
    let mut result: BtRevisionHeaders = unsafe { std::mem::zeroed() };
    unsafe {
        let rc = bt_get_revision_headers(
            ptr::null(), repo.git_dir_cstr().as_ptr(), oids.as_ptr(), 3, &mut result,
        );
        assert_ne!(rc, 0);
        assert!(result.revisions.is_null());
        assert_eq!(result.revisions_len, 0);
        assert!(result.identities.is_null());
        bt_release_revision_headers(&mut result);
    }
}

#[test]
fn repeated_authors_are_interned_and_headers_keep_request_order() {
    let repo = make_test_repo();
    let first = repo.head_oid();
    repo.write_file("a", "one");
    let next = repo.commit_all("主题\n\n正文");
    let oids = [next, first, next].map(git_oid_to_btoid);
    let mut result: BtRevisionHeaders = unsafe { std::mem::zeroed() };
    unsafe {
        assert_eq!(bt_get_revision_headers(
            ptr::null(), repo.git_dir_cstr().as_ptr(), oids.as_ptr(), 3, &mut result,
        ), 0);
        assert_eq!(result.identities_len, 1);
        assert_eq!(result.revisions_len, 3);
        let rows = std::slice::from_raw_parts(result.revisions, 3);
        assert!(rows.iter().all(|r| r.author_index == 0));
        assert_eq!(CStr::from_ptr(rows[0].subject).to_str().unwrap(), "主题");
        assert_eq!(rows[0].has_body, 1);
        assert_eq!(rows[1].has_body, 0);
        assert_eq!(CStr::from_ptr(rows[2].subject).to_str().unwrap(), "主题");
        bt_release_revision_headers(&mut result);
        bt_release_revision_headers(&mut result);
    }
}
