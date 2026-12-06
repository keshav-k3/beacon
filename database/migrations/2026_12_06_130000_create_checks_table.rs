use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("monitors", |table| {
            table.string("state").default("pending");
            table.integer("last_status_code").nullable();
            table.integer("last_response_ms").nullable();
            table.timestamp("last_checked_at").nullable();
        })
        .await?;

    tx.schema()
        .create("checks", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.integer("status_code").nullable();
            table.integer("response_ms").nullable();
            table.boolean("up");
            table.timestamp("checked_at");
        })
        .await
}
