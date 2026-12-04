/// Password-reset email delivery.
///
/// No email provider is configured for Cartznz yet, so the only
/// implementation is `DevLogMailer`, which logs the reset link at
/// debug level in development. To send real mail, implement this trait
/// for the chosen provider and construct it in the auth service —
/// nothing else in the codebase needs to change.
pub trait PasswordResetMailer: Send + Sync {
    fn send_password_reset(&self, email: &str, reset_token: &str);
}

pub struct DevLogMailer {
    pub frontend_url: String,
    pub is_production: bool,
}

impl PasswordResetMailer for DevLogMailer {
    fn send_password_reset(&self, email: &str, reset_token: &str) {
        if self.is_production {
            // Never log usable reset links in production. Until a real
            // provider is plugged in, resets cannot be delivered there.
            tracing::warn!(
                "password reset requested for {email}, but no email provider is configured"
            );
        } else {
            tracing::debug!(
                "password reset for {email}: {}/reset-password?token={reset_token}",
                self.frontend_url
            );
        }
    }
}
