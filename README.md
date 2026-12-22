# plugin-disk-image-builder

plugin-disk-image-builder is the program of the `image-builder` backend of buildc's `disk` plugin. It builds a disk image or an installer ISO with `bootc-image-builder`.

The backend's manifest and image live in the [buildc library](https://github.com/buildc-org/library/tree/main/plugins/disk/image-builder). This repository releases the program that the image installs. The program reads the `disk` plugin's interface through [plugin-disk-common](https://github.com/buildc-org/plugin-disk-common).

## How buildc runs it

buildc runs it in the `disk-image-builder` plugin image. That image adds this program to the `bootc-image-builder` image. The program reads its options from buildc's first line on its standard input and speaks buildc's plugin protocol from then on. Its tool is `bootc-image-builder`. It writes its output to the program's standard error. If the user cancels, then the program stops the running tool. It undoes the changes of the run before it exits.

## Working on it

    ./lint.sh          formatting, the dependency policy, clippy and the tests
    ./lint.sh --fix    format

A release is a `v<version>` tag that matches the version in `Cargo.toml`. It publishes a static musl build for `x86_64` and `aarch64` with its checksum, its SBOM and its provenance.
