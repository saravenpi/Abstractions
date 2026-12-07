//! The commands of the chat, in a development build only: a release build compiles none of them,
//! so no player can cheat with them. Each has a name, one line of help and what it does with the
//! world and the words after its name. They stand in for the dev keys on the function row, which
//! a keyboard without one cannot reach.

mod body;
mod pack;
mod show;

use bevy::prelude::*;

/// What a command does with the world and the words after its name: the line it answers, or why
/// it could not.
pub type Run = fn(&mut World, &[&str]) -> Result<String, String>;

/// One command of the chat.
pub struct Command {
    /// The name typed after the slash.
    pub name: &'static str,
    /// One line that says how to type it and what it does.
    pub help: &'static str,
    /// What it does.
    pub run: Run,
}

/// Every command, by name.
pub static ALL: [Command; 10] = [
    Command {
        name: "arsenal",
        help: "/arsenal: empty the pack and fill it with every gun, rounds for each and every hand weapon",
        run: pack::arsenal,
    },
    Command {
        name: "debug",
        help: "/debug: show or hide the debug overlay",
        run: show::debug,
    },
    Command {
        name: "filter",
        help: "/filter <density>: look through a neutral density filter, 5 for the surface of a star, 0 for none",
        run: show::filter,
    },
    Command {
        name: "gallery",
        help: "/gallery: open the gallery of the kit, every component in every state",
        run: show::gallery,
    },
    Command {
        name: "give",
        help: "/give <mineral> <units>: put stones in the pack, 10 when no units are given",
        run: pack::give,
    },
    Command {
        name: "heal",
        help: "/heal: make every part of the robot whole, and fill the shield and the stamina",
        run: body::heal,
    },
    Command {
        name: "help",
        help: "/help <command>: list the commands, or say what one does",
        run: help,
    },
    Command {
        name: "home",
        help: "/home: stand at the repair station of the home base, on the planet of the base",
        run: body::home,
    },
    Command {
        name: "toast",
        help: "/toast <kind>: show a sample toast of each weight, or only note, good, warn or great",
        run: show::toast,
    },
    Command {
        name: "tools",
        help: "/tools: hold the next starter tool, a basalt javelin, then a club, then empty hands",
        run: pack::tools,
    },
];

/// Returns the command called `name`, with or without its slash, or why there is none.
fn find(name: &str) -> Result<&'static Command, String> {
    let name = name.trim_start_matches('/');
    ALL.iter()
        .find(|command| command.name == name)
        .ok_or_else(|| format!("No command /{name}. /help lists them."))
}

/// Lists the commands, or says what the one named in `args` does.
fn help(_world: &mut World, args: &[&str]) -> Result<String, String> {
    let Some(name) = args.first() else {
        let names: Vec<String> = ALL
            .iter()
            .map(|command| format!("/{}", command.name))
            .collect();
        return Ok(format!(
            "Commands: {}. /help <command> says what one does.",
            names.join(" ")
        ));
    };
    find(name).map(|command| command.help.to_string())
}

/// Runs the command `body`, a line without its slash: its name, then the words it takes.
pub fn run(world: &mut World, body: &str) -> Result<String, String> {
    let mut words = body.split_whitespace();
    let name = words.next().unwrap_or_default();
    let args: Vec<&str> = words.collect();
    (find(name)?.run)(world, &args)
}
