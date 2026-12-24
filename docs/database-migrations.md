# Database migrations

Each project keeps its migrations in `projects/<project>/migrations/`, named `<UTC timestamp>_<description>.sql`. Merging to `main` applies them to the shared development database. The DBA applies them to CBT and production during a release.

## Before merging

- Edit your migration freely and test it on your local database. Recreate the database to rerun migrations.
- To test in the development environment, run your branch with `run_migrations: true` against a separate database (copy the shared one if you need its data), or merge early behind a feature flag that is off by default.
- Never apply an unmerged migration to the shared development database. It can conflict with `main` and block deployments for everyone.
- Make sure your timestamp is later than those already on `main`.

## Development environment

The application applies pending migrations when it starts and records them in `_sqlx_migrations`.

- Never change a merged migration, not even its comments, or the application will refuse to start. Add a new one instead.
- If a migration fails halfway, undo its changes by hand, delete its row from `_sqlx_migrations`, and restart the deployment.
- If a data correction would take more than a few seconds in production, run it as a separate, rerunnable job instead. Until it finishes, the code must handle uncorrected rows.

## CBT and production environments

1. After creating the release branch, list the migrations added since the previous release:

   ```bash
   git diff --name-only --diff-filter=A <previous release tag> origin/release/<version> -- 'projects/*/migrations/*.sql'
   ```

2. Ask the DBA to review and apply them, except those starting with `-- Development only`.
3. Merge each deployment PR only after the migrations have been applied to its environment.

If the DBA changes the SQL, add a migration that brings development to the approved schema, starting with `-- Development only: matches the approved version of <file>`. If the code must change too, cherry-pick that PR to the release branch.
