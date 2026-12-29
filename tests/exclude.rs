use std::error::Error;
use std::fs;

use assert_cmd::{Command, pkg_name};
use predicates::prelude::*;
use tempfile::tempdir;

#[test]
fn exclude_directories_only() -> Result<(), Box<dyn Error>> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir_all(root.join("cache-1/nested"))?;
    fs::create_dir_all(root.join("src/cache-2"))?;
    fs::create_dir_all(root.join("src/tmp"))?;
    fs::create_dir_all(root.join("other/tmp"))?;
    fs::write(root.join("cache-1/nested/data"), "excluded")?;
    fs::write(root.join("src/cache-2/data"), "excluded")?;
    fs::write(root.join("src/tmp/data"), "excluded")?;
    fs::write(root.join("other/tmp/data"), "keep")?;
    fs::write(root.join("cache-3"), "file")?;

    let mut cmd = Command::cargo_bin(pkg_name!())?;
    cmd.args(["--debug", "-f", "oneline"])
        .args(["--exclude", "cache-*", "--exclude", "src/tmp"])
        .args(["1", "90", "--"])
        .arg(root);

    cmd.assert()
        .success()
        .stdout(format!(
            "1:8:8:8:2:2:2:{0}\n90:8:8:8:2:2:2:{0}\n",
            root.display()
        ))
        .stderr(
            predicate::str::contains(
                root.join("cache-1/nested").display().to_string(),
            )
            .not(),
        );

    Ok(())
}

#[test]
fn exclude_input_directories() -> Result<(), Box<dyn Error>> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("skip"))?;
    fs::create_dir(root.join("keep"))?;
    fs::write(root.join("keep/file"), "text")?;

    let mut cmd = Command::cargo_bin(pkg_name!())?;
    cmd.current_dir(root)
        .args(["-f", "oneline", "--exclude", "sk?p", "1"])
        .write_stdin("skip\nkeep\n");

    cmd.assert().success().stdout("1:4:4:4:1:1:1:keep\n");

    Ok(())
}

#[test]
fn invalid_exclude_pattern() -> Result<(), Box<dyn Error>> {
    let mut cmd = Command::cargo_bin(pkg_name!())?;
    cmd.args(["-f", "oneline", "--exclude", "[", "1", "--", "."]);

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid --exclude"))
        .stdout("");

    Ok(())
}

#[cfg(feature = "storage-scale")]
#[test]
fn exclude_conflicts_with_storage_scale() -> Result<(), Box<dyn Error>> {
    for args in [
        &["--storage-scale"][..],
        &["--gpfs-N", "all"],
        &["--spectrum-scale-g", "."],
        &["--storage-scale-s", "."],
    ] {
        let mut cmd = Command::cargo_bin(pkg_name!())?;
        cmd.args(["-f", "oneline", "--exclude", "cache"])
            .args(args)
            .args(["1", "--", "."]);

        cmd.assert()
            .failure()
            .stderr(predicate::str::contains("cannot be used with"));
    }

    Ok(())
}
