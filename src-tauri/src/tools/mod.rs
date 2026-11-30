mod guild_info;
mod rate_limiter;
mod stash;

use crate::error::ToolError;
use crate::jobs::{Ctx, Tool};

pub async fn run(ctx: &Ctx, tool: Tool) -> Result<(), ToolError> {
    match tool {
        Tool::Stash => stash::run(ctx).await,
    }
}
