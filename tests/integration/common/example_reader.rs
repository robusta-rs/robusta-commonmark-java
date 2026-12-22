//! Reader for files containing examples of CommonMark source and the expected HTML rendering (e.g. spec.txt).

pub struct Example {
    pub source: String,
    pub html: String,
}

enum State {
    Before,
    Source,
    Html,
}

pub fn read_examples(file: &str) -> Vec<Example> {
    let mut examples = Vec::new();
    let mut state = State::Before;
    let mut source = String::new();
    let mut html = String::new();
    // A line ends as it does for Java's `BufferedReader`, also at a lone `\r`
    // examples use "rightwards arrow" to show tab
    for line in file.replace("\r\n", "\n").replace('\u{2192}', "\t").split(['\n', '\r']) {
        match state {
            State::Before => {
                if line.starts_with("```````````````````````````````` example") {
                    state = State::Source;
                }
            }
            State::Source if line == "." => state = State::Html,
            State::Source => {
                source.push_str(line);
                source.push('\n');
            }
            State::Html if line == "````````````````````````````````" => {
                state = State::Before;
                examples.push(Example {
                    source: std::mem::take(&mut source),
                    html: std::mem::take(&mut html),
                });
            }
            State::Html => {
                html.push_str(line);
                html.push('\n');
            }
        }
    }
    examples
}
