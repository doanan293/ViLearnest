//! Tests of the adapters against a real database and small local servers.

#![cfg(test)]

mod accounts;
mod courses;
mod enrollments;
mod imports;
mod migrator;
mod profiles;
mod s3;
mod smtp;
mod stripe;
