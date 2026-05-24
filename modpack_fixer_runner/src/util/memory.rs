use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct Memory {
    bytes: usize,
}

static MULTIPLIER_LABELS: [(usize, &'static [&'static str]); 9] = [
    (1_usize, &["b", "bytes"]),
    (1_000_usize, &["k", "kb", "kilobytes"]),
    (1_024_usize, &["kib", "kibibytes"]),
    (1_000_usize.pow(2), &["m", "mb", "megabytes"]),
    (1_024_usize.pow(2), &["mib", "mibibytes"]),
    (1_000_usize.pow(3), &["g", "gb", "gigabytes"]),
    (1_024_usize.pow(3), &["gib", "gibibytes"]),
    (1_000_usize.pow(4), &["t", "tb", "terabytes"]),
    (1_024_usize.pow(4), &["tib", "tibibytes"]),
];

impl Memory {
    pub fn to_max_jvm_string(&self) -> String {
        return format!("-Xmx{}", self.bytes);
    }

    pub fn get_bytes(&self) -> usize {
        return self.bytes;
    }
}

impl FromStr for Memory {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut num_str = String::from("");
        let mut label_str = String::from("");
        let mut in_num = true;

        value.chars().for_each(|c| {
            if in_num {
                if c.is_numeric() {
                    num_str.push(c);
                } else {
                    in_num = false;
                    label_str.push(c);
                }
            } else {
                label_str.push(c)
            }
        });

        label_str.make_ascii_lowercase();

        let mut multiplier: Option<usize> = None;

        for (curr_multiplier, labels) in MULTIPLIER_LABELS {
            if labels.iter().any(|mult_label| *label_str == **mult_label) {
                multiplier = Some(curr_multiplier)
            }
        }

        let Some(multiplier) = multiplier else {
            return Err("Invalid memory label specified");
        };

        let num = num_str
            .parse::<usize>()
            .map_err(|_| "Invalid memory amount specified")?;

        Ok(Self {
            bytes: num * multiplier,
        })
    }
}
