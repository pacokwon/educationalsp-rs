use std::{
    fs::{File, OpenOptions},
    io::{BufReader, BufWriter, Write, stdin, stdout},
};

use educationalsp_rs::{
    rpc::{handle_content, read_content},
    state::State,
};

fn get_logger(filename: &str) -> BufWriter<File> {
    let f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(filename)
        .unwrap();

    BufWriter::new(f)
}

fn main() -> std::io::Result<()> {
    let mut logger = get_logger("./log.txt");
    let mut reader = BufReader::new(stdin().lock());
    let mut writer = BufWriter::new(stdout().lock());
    let mut state = State::new();

    loop {
        let content = match read_content(&mut reader) {
            Some(content) => content,
            None => break,
        };
        logger.write_fmt(format_args!("{}\n", content))?;
        logger.flush()?;

        handle_content(&mut state, &mut writer, &mut logger, &content)?;
    }

    Ok(())
}
