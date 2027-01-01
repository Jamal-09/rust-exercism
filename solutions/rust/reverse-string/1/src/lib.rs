use unicode_segmentation::UnicodeSegmentation;

pub fn reverse(input: &str) -> String {
    let mut output = vec![];

    for char in input.graphemes(true) {
        output.insert(0, char);
    }

    output.join("")
}
