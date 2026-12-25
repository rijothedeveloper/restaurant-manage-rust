use sqlx::{Connection, PgConnection};
use std::process::ExitCode;

async fn seed(url: &str) -> Result<u64, sqlx::Error> {
    let mut conn = PgConnection::connect(url).await?;
    let mut tx = conn.begin().await?;
    let mut changed = 0;
    for sql in [
        include_str!("../../dev/restaurants.sql"),
        include_str!("../../dev/locations.sql"),
        include_str!("../../dev/menu.sql"),
        include_str!("../../dev/hours.sql"),
    ] {
        changed += sqlx::raw_sql(sql).execute(&mut *tx).await?.rows_affected();
    }
    tx.commit().await?;
    Ok(changed)
}

#[tokio::main]
async fn main() -> ExitCode {
    let Ok(url) = std::env::var("MIGRATION_DATABASE_URL") else {
        return ExitCode::FAILURE;
    };
    match seed(&url).await {
        Ok(0) => println!("Seed unchanged."),
        Ok(n) => println!("Seeded {n} rows."),
        Err(_) => {
            eprintln!("Seed failed. Check the local database and migrations.");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
