use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.string("title");
            table.text("body");
            table.timestamp("published_at").nullable().index();
            table.timestamps();
        })
        .await
}
