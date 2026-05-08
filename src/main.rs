use std::fs;
use std::io::Write;

struct Mdoc {
    body: Vec<String>,
}

fn read_file(file_path: String) -> Vec<String> {
    let contents: Vec<String> = fs::read_to_string(file_path)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();

    return contents;
}

fn md_transform(text: Vec<String>) -> Mdoc {
    let mut body = Vec::new();

    let html_header = String::from("<h2></h2>\n");
    let html_pgraph = String::from("<p></p>\n");

    for i in text {
        if i.contains("#") {
            let mut new_title = i.replacen('#', "", 6);
            new_title = new_title.replacen(' ', "", 1);
            let mut new_header = html_header.clone();
            new_header.insert_str(4, new_title.as_str());

            body.push(new_header.clone());

            new_title.clear();
            new_header.clear();
        } else {
            if !i.is_empty() {
                let mut new_text = md_emphasis(i.clone());
                let mut new_pgraph = html_pgraph.clone();
                new_pgraph.insert_str(3, i.as_str());

                body.push(new_pgraph.clone());

                new_pgraph.clear();
            }
        }
    }

    let doc = Mdoc { body };

    return doc;
}

fn md_emphasis(text: String) {
    let md_bold = String::from("<strong></strong>");
    let md_italic = String::from("<em></em>");

    let mut bold_index: Vec<u16> = Vec::new();
    let mut italic_index: Vec<u16> = Vec::new();

    let mut text_vec = text.char_indices();

    for (i, c) in text_vec {
        if c == '*' || c == '_' {
            if text_vec.nth(i + 1) == (i + 1, '*') {}
        }
    }
}

fn main() {
    let file_path = String::from("page.md");
    let mut write_path = fs::File::create("page.html").expect("Unable to create file");
    let text = read_file(file_path);
    let doc = md_transform(text);

    for i in &doc.body {
        println!("{0}", i);
    }

    for i in doc.body {
        write_path.write_all(i.as_ref());
    }
}
