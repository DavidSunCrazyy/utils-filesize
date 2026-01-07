use std::env;
use std::fmt::Debug;
use std::fs::{write, File, OpenOptions};
use std::io::{BufRead, Write, Error, BufReader};
use std::path::Path;
use walkdir::WalkDir;

fn read_len(d:u64) -> String {
    if (d<1028) {
        return format!("{}B",d);
    }
    else if (d<1028*1028) {
        return format!("{}KB",d/1028);
    }
    else {
        return format!("{}MB",d/1056784);
    }
}

fn main()->Result<(), Error> {
    let current_dir = env::current_dir()?;
    let mut c = 0;

    let mut file = OpenOptions::new().append(true).create(true).open("output.txt").unwrap();


    for entry in WalkDir::new(".")
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| !e.file_type().is_dir()&&!(e.file_name()=="output.txt"||e.file_name()=="filesize.exe")) {
        c+=1;
        let f_name = String::from(entry.file_name().to_string_lossy());
        let f_data = entry.metadata().unwrap();
        let mut f1 = String::new();
        let mut f2 = String::new();
        if let Some(x) = f_name.rfind('.') {
            f1 = f_name.split_at(x).0.to_string();
            f2 = f_name.split_at(x).1.to_string();
        }
        else {
            f1 = f_name;
        }
        file.write_all(format!("{}|{}|{}|{}\n",c, f1,read_len(f_data.len()),f2).as_bytes());
    }

    Ok(())
}
