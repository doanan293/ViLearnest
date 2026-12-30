//! Who is asking.

use crate::{error::AppError, ids::UserId};

/// What a user may do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    /// Learns.
    User,
    /// Manages courses and users.
    Admin,
}

impl Role {
    /// Reads the stored role. A missing or unknown one gives no extra rights.
    #[must_use]
    pub fn parse(value: Option<&str>) -> Self {
        if value == Some("admin") {
            Self::Admin
        } else {
            Self::User
        }
    }
}

/// The signed-in user of a request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Actor {
    /// The user's id.
    pub user_id: UserId,
    /// The user's role.
    pub role: Role,
}

impl Actor {
    /// Lets only admins through.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` for everyone else.
    pub fn require_admin(&self) -> Result<(), AppError> {
        match self.role {
            Role::Admin => Ok(()),
            Role::User => Err(AppError::forbidden(
                "ADMIN_REQUIRED",
                "Only an admin may do this",
            )),
        }
    }

    /// Lets the user `id` and admins through.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` for everyone else.
    pub fn require_self_or_admin(&self, id: &UserId) -> Result<(), AppError> {
        if self.user_id == *id {
            Ok(())
        } else {
            self.require_admin()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor(role: Option<&str>) -> Actor {
        Actor {
            user_id: UserId::new("u1"),
            role: Role::parse(role),
        }
    }

    #[test]
    fn only_the_admin_role_passes() {
        assert!(actor(Some("admin")).require_admin().is_ok());
        for role in [None, Some("user"), Some("Admin"), Some("")] {
            let error = actor(role).require_admin().unwrap_err();
            assert_eq!(error.code, "ADMIN_REQUIRED");
        }
    }
}
