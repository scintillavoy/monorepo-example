fn main() {
    // `sqlx::migrate!` can't detect new migration files on its own.
    println!("cargo:rerun-if-changed=migrations");
}
