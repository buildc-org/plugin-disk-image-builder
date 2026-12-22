use plugin_disk_common::{Error, Request, Runner, Ui};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    plugin_disk_common::main(|_| || {}, build)
}

fn build(request: &Request, runner: &Runner, ui: &mut Ui) -> Result<(), Error> {
    runner.run(&mut command(request))?;
    ui.note(&format!("wrote out/{}", request.target))
}

fn command(request: &Request) -> Command {
    let mut bib = Command::new("bootc-image-builder");
    bib.args(["build", "--type", request.kind.name()]);
    if let Some(filesystem) = &request.filesystem {
        bib.args(["--rootfs", filesystem]);
    }
    bib.arg("--output")
        .arg(request.out_dir())
        .arg(&request.target_image);
    bib
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugin_disk_common::Kind;

    fn said(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    fn request(filesystem: Option<&str>) -> Request {
        Request {
            kind: Kind::Iso,
            target: "web".into(),
            target_image: "localhost/web:latest".into(),
            filesystem: filesystem.map(str::to_string),
            bootloader: None,
            composefs: false,
            published_image: None,
            size: None,
        }
    }

    #[test]
    fn the_build_writes_under_the_target_folder() {
        assert_eq!(
            said(&command(&request(Some("xfs")))),
            [
                "build",
                "--type",
                "iso",
                "--rootfs",
                "xfs",
                "--output",
                "/repo/out/web",
                "localhost/web:latest"
            ]
        );
    }

    #[test]
    fn no_filesystem_leaves_the_root_filesystem_to_the_image() {
        assert!(!said(&command(&request(None))).contains(&"--rootfs".to_string()));
    }
}
