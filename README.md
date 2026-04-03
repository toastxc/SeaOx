# SeaOx
Batteries included Dioxus & sea-orm fullstack framework
### Serving Your App

Run the following command in the root of your project to start developing with the default platform:

```bash
dx serve --package app --platform web
```

### Generate a migration
```text
sea-orm-cli migrate generate migration_name
```
### run a migration f r e s h 
```text 
cargo run --package migration fresh
```
```text
### Generate entities from migration
```text
sea-orm-cli generate entity --output-dir ./entity/src --entity-format dense -l --with-serde both
```

### Structure
```text 
.
├── app # front and back end
│   ├── assets # web assests (images)
│   ├── src
│   │   ├── components # reusable parts of views
│   │   ├── database # database connector
│   │   ├── main.rs
│   │   ├── controller # api routes for pages
│   │   └── views
├── migration # database driver (and migrations)
│   └── src
│       ├── lib.rs
│       ├── m20220101_000001_create_table.rs
│       └── main.rs
