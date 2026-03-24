use std::sync::Arc;
use worker::{D1Database, Env};

use crate::error::AppError;

pub fn get_db(env: &Arc<Env>) -> Result<D1Database, AppError> {
    env.d1("cf_db").map_err(AppError::Worker)
}