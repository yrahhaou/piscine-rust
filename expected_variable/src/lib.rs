use convert_case::{Case, Casing};


fn edit_distance(source: &str, target: &str) -> usize {
    let m = source.len();
    let n = target.len();
    let source_chars: Vec<char> = source.chars().collect();
    let target_chars: Vec<char> = target.chars().collect();

    let mut dp = vec![vec![0; n + 1]; m + 1];

    for i in 0..=m {
        dp[i][0] = i;
    }
    for j in 0..=n {
        dp[0][j] = j;
    }

    for i in 1..=m {
        for j in 1..=n {
            if source_chars[i - 1] == target_chars[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + std::cmp::min(
                    dp[i - 1][j - 1], // substitution
                    std::cmp::min(
                        dp[i - 1][j],   // deletion
                        dp[i][j - 1],   // insertion
                    ),
                );
            }
        }
    }

    dp[m][n]
}

pub fn expected_variable(compared_string: &str, expected_string: &str) -> Option<String> {
    
    let compared_string = compared_string.to_lowercase();
    let expected_string = expected_string.to_lowercase();
    if !compared_string.is_case(Case::Snake) && !compared_string.is_case(Case::Camel) {
        return None;
    }

    // Calculate edit distance
    let similarity_percentage = edit_distance(&compared_string, &expected_string) as i32;
    let per = 100 - (similarity_percentage * 100) as i32 / expected_string.len() as i32;
    // Check if similarity is more than 50%
    if per >= 50 {
        return Some(format!("{per}%"));
    }

    None
}