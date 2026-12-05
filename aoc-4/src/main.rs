/// Advent of Code 2026 — Day 4 (Part 1 & 2)
use std::sync::LazyLock;

/// Collect the input into a LazyLock'd vector of Barcodes
static INPUT: LazyLock<Vec<Barcode>> = LazyLock::new(|| {
    let mut tmp_vec: Vec<Barcode> = vec![];
    let input = include_str!("../input.txt")
        .lines();

    for i in input {
        let chars: Vec<char> = i.chars().collect();
        tmp_vec.push(Barcode {
            content: chars
                .iter()
                .map(|c| match c {
                    'r' => BarcodeElement::Red,
                    'o' => BarcodeElement::Orange,
                    'y' => BarcodeElement::Yellow,
                    'g' => BarcodeElement::Green,
                    'b' => BarcodeElement::Blue,
                    'v' => BarcodeElement::Violet,
                    '?' => BarcodeElement::Missing,
                    _ => unreachable!("unexpected barcode character"),
                })
                .collect(),
        });
    }

    tmp_vec
});

/// Elements which can compose a Barcode.
/// 
/// Missing is purely a placeholder state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarcodeElement {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Missing
}

/// Data-driven implemention for Barcode
#[derive(Debug)]
struct Barcode {
    content: Vec<BarcodeElement>,
}

/// Calculates the cheapest reprint length, either for joined barcodes or each barcode separately.
fn calculate_cheapest_reprint(join: bool) -> usize {
    let calculate = |content: &[BarcodeElement]| {
        let length = content.len();

        for period in 1..=length {
            let mut residue = vec![None; period];
            let mut valid = true;

            for (position, &element) in content.iter().enumerate() {
                if element == BarcodeElement::Missing {
                    continue;
                }

                let residue_index = position % period;
                match residue[residue_index] {
                    Some(existing) if existing != element => {
                        valid = false;
                        break;
                    }
                    Some(_) => {}
                    None => residue[residue_index] = Some(element),
                }
            }

            if valid {
                return period;
            }
        }

        length
    };

    if join {
        let content: Vec<BarcodeElement> = INPUT
            .iter()
            .flat_map(|barcode| barcode.content.iter().copied())
            .collect();
        calculate(&content)
    } else {
        INPUT.iter().map(|barcode| calculate(&barcode.content)).sum()
    }
}

fn main() {
    LazyLock::force(&INPUT);

    println!("{:#?}", calculate_cheapest_reprint(true));
}
