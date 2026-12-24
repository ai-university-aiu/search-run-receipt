// Import the shared helpers - Purpose: Example files and command running
mod common;
// Import the helpers by name - Purpose: Short test bodies
use common::*;
// Import the property testing tools - Purpose: Many generated cases
use proptest::prelude::*;

// Define a function called table with rows - Purpose: Write generated rows as an export
fn table(rows: &[(i64, u8, bool)]) -> String {
    // Create the header - Purpose: The example columns
    let mut text = "trial_identifier,status,accuracy,size_megabytes,learning_rate\n".to_string();
    // Loop block: for each row, write a line - Purpose: Accuracy is given in thousandths
    for (index, (accuracy, size, complete)) in rows.iter().enumerate() {
        // Write the line - Purpose: A failed status when not complete
        text.push_str(&format!("t{index:03},{},{}e-3,{size},0.1\n", if *complete { "complete" } else { "failed" }, accuracy));
    }
    // Return the table - Purpose: Hand it to the test
    text
}

// Define the properties - Purpose: Agreement with a simple sort and independence from row order
proptest! {
    // Set the case count - Purpose: Enough variety with a quick run
    #![proptest_config(ProptestConfig::with_cases(200))]

    // Mark the test - Purpose: The tool and a simple sort agree
    #[test]
    // Define the property - Purpose: Same best trial or the same tie
    fn agrees_with_a_simple_sort(rows in proptest::collection::vec((-20i64..20, 40u8..60, any::<bool>()), 1..25)) {
        // Keep eligible rows - Purpose: Complete and within the size limit
        let mut eligible: Vec<(i64, i64, String)> = rows.iter().enumerate().filter(|(_, row)| row.2 && row.1 <= 50).map(|(index, row)| (-row.0, i64::from(row.1), format!("t{index:03}"))).collect();
        // Sort them - Purpose: Best first
        eligible.sort();
        // Decide the expected winner - Purpose: None when empty or tied
        let expected = match eligible.as_slice() { [] => None, [first, rest @ ..] => if rest.first().is_some_and(|next| next.0 == first.0 && next.1 == first.1) { None } else { Some(first.2.clone()) } };
        // Run the tool - Purpose: Declare the first trial
        let (code, report) = common_check(&table(&rows), &RULE.replace(",\"declared_trial_count\":4", ""), "t000");
        // Compare the winners - Purpose: Agreement
        prop_assert_eq!(report["computed_winner"].as_str().map(str::to_string), expected.clone());
        // Compare the code - Purpose: Zero only when t000 is that winner
        prop_assert_eq!(code, i32::from(expected.as_deref() != Some("t000")));
    }

    // Mark the test - Purpose: Row order does not matter
    #[test]
    // Define the property - Purpose: Only the source hash and the seal differ
    fn row_order_does_not_change_the_receipt(rows in proptest::collection::vec((-20i64..20, 40u8..60, any::<bool>()), 1..12)) {
        // Write the table - Purpose: In order
        let forward = table(&rows);
        // Reverse the data rows - Purpose: Another order
        let mut lines: Vec<&str> = forward.lines().collect();
        // Reverse after the header - Purpose: Keep the header first
        lines[1..].reverse();
        // Build both receipts - Purpose: Same rule
        let (mut first, mut second) = (common_receipt(&forward, RULE, "t000").1, common_receipt(&(lines.join("\n") + "\n"), RULE, "t000").1);
        // Loop block: for each receipt, drop the two differing members - Purpose: The rest must be equal
        for receipt in [&mut first, &mut second] {
            // Drop the source hash - Purpose: The bytes differ
            receipt.as_object_mut().unwrap().remove("trials_source_hash");
            // Drop the seal - Purpose: It covers the source hash
            receipt.as_object_mut().unwrap().remove("content_hash");
        }
        // Expect equality - Purpose: Order independence
        prop_assert_eq!(first, second);
    }

    // Mark the test - Purpose: Exact decimal order matches integer order
    #[test]
    // Define the property - Purpose: Compare scaled integers both ways
    fn decimal_order_matches_integers(left in any::<i64>(), right in any::<i64>(), scale in -30i32..30) {
        // Parse both with the same scale - Purpose: The order must not change
        let parse = |value: i64| search_run_receipt::exact_decimal::exact_decimal_parse(&format!("{value}e{scale}")).unwrap();
        // Expect the same ordering - Purpose: Exactness
        prop_assert_eq!(parse(left).cmp(&parse(right)), left.cmp(&right));
        // Expect the normal form to read back - Purpose: Text is faithful
        prop_assert_eq!(search_run_receipt::exact_decimal::exact_decimal_parse(&search_run_receipt::exact_decimal::exact_decimal_text(&parse(left))).unwrap(), parse(left));
    }

    // Mark the test - Purpose: No input makes the reader crash
    #[test]
    // Define the property - Purpose: Any text ends in a known exit code
    fn arbitrary_text_never_crashes(trials in "[a-z0-9_,\"\\n ]{0,80}") {
        // Run the check - Purpose: Random export
        let (code, _) = common_check(&trials, RULE, "trial_52");
        // Expect a documented code - Purpose: Never a crash
        prop_assert!([0, 1, 2].contains(&code));
    }
}
