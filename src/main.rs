use std::env;
use std::fs::{OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

fn main() {
    // Şu anki çalışma dizinini al
    let cwd = env::current_dir().expect("Çalışma dizini alınamadı");
    let new_path = cwd.to_str().expect("Path stringe çevrilemedi");

    // Ev dizini al
    let home_dir = env::var("HOME").expect("HOME environment variable not set");

    // .zshrc dosyasının yolu
    let zshrc_path = PathBuf::from(format!("{}/.zshrc", home_dir));

    // Dosyayı oku
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(&zshrc_path)
        .expect("Cannot open ~/.zshrc");

    let reader = BufReader::new(&file);
    let lines: Vec<String> = reader.lines().map(|l| l.expect("Error reading line")).collect();

    let export_line = format!("export PATH=\"$PATH:{}\"", new_path);

    if lines.iter().any(|line| line.trim() == export_line) {
        println!("Path zaten ~/.zshrc içinde.");
        return;
    }

    let mut file = OpenOptions::new()
        .append(true)
        .open(&zshrc_path)
        .expect("Cannot open ~/.zshrc for appending");

    writeln!(file, "{}", export_line).expect("Dosyaya yazılamadı");

    println!("{} PATH'e eklendi. Terminali yeniden başlatın veya 'source ~/.zshrc' yapın.", new_path);
}
