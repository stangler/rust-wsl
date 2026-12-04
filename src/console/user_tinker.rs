use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create, fetch and delete a User (tinker-style exercise).
#[command("user:tinker")]
pub async fn user_tinker(console: &mut Console) -> laravel::Result<()> {
    // Clean up leftovers from a previous run.
    User::query()
        .filter(User::email.eq("test@example.com"))
        .delete()
        .await?;

    // 1. Create one User.
    let user = create!(User {
        name: "Test User",
        email: "test@example.com",
        password: "password",
    })
    .await?;
    console.info(format!(
        "[create] id={} name={} email={}",
        user.id, user.name, user.email
    ));

    // 2. Fetch it back.
    if let Some(found) = User::find(user.id).await? {
        console.info(format!("[find] id={} email={}", found.id, found.email));
    }
    let all = User::all().await?;
    console.info(format!("[all] count={}", all.len()));

    // 3. Delete it.
    user.delete().await?;
    console.info("[delete] done");

    // 4. Confirm it is gone.
    let count = User::query().count().await?;
    console.info(format!("[count] {}", count));

    Ok(())
}
