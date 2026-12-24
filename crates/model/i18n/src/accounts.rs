/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:31:44.075662
+ Revised: 	2026/12/24 13:47:19.654809
*/

//! The account: making one, getting in, and what can be done with it.

/// The account: making one, getting in, and what can be done with it. `{}` marks a value.
#[derive(Clone, Copy, Debug)]
pub struct Accounts {
    /// Why there is an account.
    pub welcome: &'static str,
    /// Makes an account.
    pub create: &'static str,
    /// Goes to signing in.
    pub have_one: &'static str,
    /// The server can't be reached the first time.
    pub offline: &'static str,
    /// Starts without an account.
    pub start: &'static str,
    /// The username field.
    pub username: &'static str,
    /// What a username may be.
    pub username_hint: &'static str,
    /// The password field.
    pub password: &'static str,
    /// What a password may be.
    pub password_hint: &'static str,
    /// Shows the password.
    pub show: &'static str,
    /// Signs in.
    pub sign_in: &'static str,
    /// Goes to the recovery code.
    pub forgot: &'static str,
    /// The recovery code field.
    pub code: &'static str,
    /// Where the recovery code comes from.
    pub recover_hint: &'static str,
    /// The new password field.
    pub new_password: &'static str,
    /// Uses the recovery code.
    pub recover: &'static str,
    /// Over the new recovery code.
    pub code_title: &'static str,
    /// Why it matters.
    pub code_hint: &'static str,
    /// Copies the code.
    pub copy: &'static str,
    /// It was copied.
    pub copied: &'static str,
    /// The person kept the code.
    pub code_kept: &'static str,
    /// The account's training is coming down.
    pub fetching: &'static str,
    /// Goes to the privacy page.
    pub privacy: &'static str,
    /// The server can't be reached.
    pub unreachable: &'static str,
    /// The name or the password is wrong.
    pub wrong: &'static str,
    /// The name or the recovery code is wrong.
    pub wrong_code: &'static str,
    /// The username is someone else's.
    pub taken: &'static str,
    /// The username can't be used.
    pub bad_username: &'static str,
    /// The password can't be used.
    pub weak: &'static str,
    /// Too many tries: the minutes to wait.
    pub too_many: &'static str,
    /// The server takes no new accounts.
    pub closed: &'static str,
    /// Anything else went wrong.
    pub failed: &'static str,
    /// The account's screen and its line in Settings.
    pub title: &'static str,
    /// There is no account yet.
    pub none: &'static str,
    /// Everything is in the account.
    pub saved: &'static str,
    /// A round of syncing is under way.
    pub saving: &'static str,
    /// Records not in the account yet: how many.
    pub waiting: &'static str,
    /// The same, when it wasn't the connection: how many.
    pub refused: &'static str,
    /// The server ended the session.
    pub expired: &'static str,
    /// Changes the password.
    pub change_password: &'static str,
    /// The current password field.
    pub current_password: &'static str,
    /// The password was changed.
    pub changed: &'static str,
    /// The devices signed in.
    pub devices: &'static str,
    /// Beside this device.
    pub this_one: &'static str,
    /// Signs out the other devices.
    pub sign_out_others: &'static str,
    /// Downloads everything.
    pub export: &'static str,
    /// Where the download went.
    pub exported: &'static str,
    /// Signs out.
    pub sign_out: &'static str,
    /// What signing out does.
    pub sign_out_hint: &'static str,
    /// Signing out would lose some: how many.
    pub sign_out_loses: &'static str,
    /// Signs out and loses them.
    pub sign_out_anyway: &'static str,
    /// Asks the server again.
    pub retry: &'static str,
    /// Deletes the account.
    pub delete: &'static str,
    /// What deleting does.
    pub delete_hint: &'static str,
    /// Leaves things as they are.
    pub cancel: &'static str,
}
