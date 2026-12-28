//! Engines on another computer, started over SSH. The person's own keys let them in.

use std::process::Command;

/// The program that connects.
pub const SSH: &str = "ssh";

/// What to pass to `ssh` to run a program there. `None` if this is no address or no program:
/// the first goes to `ssh`, the second to a shell on the other side.
pub fn ssh_args(address: &str, program: &str) -> Option<Vec<String>> {
    let is_plain = |text: &str, extra: &str| {
        !text.is_empty()
            && !text.starts_with('-')
            && text.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
    };
    let (user, rest) = address.split_once('@').unwrap_or(("me", address));
    let (host, port) = rest.split_once(':').unwrap_or((rest, "22"));
    let is_valid = is_plain(user, "._-")
        && is_plain(host, "._-")
        && port.parse::<u16>().is_ok()
        && is_plain(program, "._-+/~");
    // It cannot ask for a password, and notices when the other side is gone.
    let options = ["BatchMode=yes", "ConnectTimeout=8", "ServerAliveInterval=15"];
    is_valid.then(|| {
        let options = options.into_iter().flat_map(|option| ["-o".to_owned(), option.to_owned()]);
        options.chain([format!("ssh://{address}"), program.to_owned()]).collect()
    })
}

/// How many threads the other computer can run, if it says.
pub fn remote_cores(args: &[String]) -> Option<usize> {
    let (_, connection) = args.split_last()?;
    let mut command = Command::new(SSH);
    command.args(connection).args(["getconf", "_NPROCESSORS_ONLN"]);
    let answer = crate::session::hide_window(&mut command).output().ok()?;
    String::from_utf8(answer.stdout).ok()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_addresses() {
        let args = ssh_args("ann@chess.example.com:2222", "~/bin/stockfish").unwrap();
        assert_eq!(args[args.len() - 2..], ["ssh://ann@chess.example.com:2222", "~/bin/stockfish"]);
        assert!(ssh_args("server", "stockfish").is_some());
    }

    #[test]
    fn refuses_anything_that_could_be_a_command() {
        for address in ["", "-oProxyCommand=x", "ann@-x", "a b", "a;b", "a:b", "@a", "a@b@c"] {
            assert!(ssh_args(address, "stockfish").is_none(), "{address}");
        }
        for program in ["", "stockfish; rm x", "$(x)", "a b", "-x", "`x`", "a\nb"] {
            assert!(ssh_args("server", program).is_none(), "{program}");
        }
    }
}
