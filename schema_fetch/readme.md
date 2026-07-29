# schema_fetch

Downloads the latest `server.jar` and runs the data generator from it and  
copies the generated schema file into `$crate/schema.json`.

You need a supported `java` version to run this.

## Running
```sh
cd schema_fetch
# Assumes you are running in the schema_fetch directory
# otherwise the files are not gonna get placed properly
cargo r -r -- release
# or 
cargo r -r -- snapshot
# if no argument it defaults to release
```