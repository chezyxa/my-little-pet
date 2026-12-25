mod aide;
mod app;
mod art;
mod autostart;
mod bits;
mod canvas;
mod character;
mod config;
mod finds;
mod home;
mod pet;
mod places;
mod sheet;
mod skins;
mod skins_cli;
mod skins_menu;
mod snail;
mod sound;
mod sys;
mod update;
mod world;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let result = match (args.get(1).map(String::as_str), args.get(2)) {
        (Some("--sheet"), Some(path)) => sheet::write(path),
        (Some("--bits"), Some(path)) => sheet::bits(path),
        (Some("--icon"), Some(path)) => sheet::icon(path, pet::Costume::None),
        (Some("--version"), _) => {
            println!("{}", update::CURRENT);
            Ok(())
        }
        (Some("--update"), _) => update::cli().map_err(std::io::Error::other),
        (Some("--check" | "--preview"), _) => skins_cli::run(&args),
        _ => {
            app::run();
            Ok(())
        }
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
