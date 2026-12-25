//! Read-only: print the All apps list the launcher picker will show.
fn main() {
    match deckhand_win::apps::list() {
        Ok(apps) => {
            println!("{} apps", apps.len());
            for a in apps.iter().take(25) {
                println!("{}\t{}", a.name, a.target);
            }
        }
        Err(e) => eprintln!("{e}"),
    }
}
