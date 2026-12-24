<h1 align="center">Search Run Receipt</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache-2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/version-0.1.0-green?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Rechecks the declared winner of an automated model search against the stated selection rule, and seals the evidence in a receipt.</strong></p>

---

## What it does

An automated model search tries many models and usually shows you only the winner. `search_run_receipt` reads the exported trials (CSV or JSON, from any framework) and your selection rule, recomputes the best trial by exact decimal comparison, names every reason the declared winner fails, and writes a receipt sealed with a SHA-256 content hash. Anyone can recheck the verdict from the receipt alone.

It does not run or reproduce searches, does not correct for selection bias, and cannot see trials that were left out before sealing. The hash detects later edits; it is not a signature.

## Try it

```
cargo build --release
cd conformance/inputs
../../target/release/search_run_receipt check --trials trials.csv --rule rule.json --declared_winner trial_37
../../target/release/search_run_receipt build --trials trials.csv --rule rule.json --declared_winner trial_52 --output /tmp/receipt.json
../../target/release/search_run_receipt check --receipt /tmp/receipt.json
```

The first check exits with 1 and reports that `trial_52` should have won. A rule file looks like this:

```json
{"rule_version":"1","metric":"accuracy","direction":"maximize",
 "tie_break":[{"column":"size_megabytes","direction":"minimize"}],
 "constraints":[{"column":"size_megabytes","operator":"less_than_or_equal","value":"50"}],
 "parameter_columns":["learning_rate"],"declared_trial_count":4}
```

For a framework that names its columns differently, set `trial_identifier_column`, `status_column` and `eligible_statuses`. The schemas in [schemas/](schemas/) describe every file.

Exit codes: 0 valid, 1 finding, 2 configuration or schema error, 3 unreadable input or unwritable output, 4 internal error.

## Status and testing

Version 0.1.0. `cargo test` runs 25 tests and all pass; `EMULATOR_TESTS=1 cargo test --all-features` runs 31 and all pass; clippy reports no warnings. Tested on one Linux machine only.

| Platform | Feature flag | Status |
|---|---|---|
| Local files | default build | built and tested on Linux |
| Amazon S3 (`s3://`) | `amazon_web_services` | tested against the moto emulator only |
| Azure Blob (`abfss://`) | `microsoft_azure` | tested against the Azurite emulator (blob endpoint) only |
| Google Cloud Storage (`gs://`) | `google_cloud` | reading tested on fake-gcs-server; written bytes reached storage-testbench but the adapter reported an error there, so a successful write is untested |

No real cloud was ever contacted. The default build contains no cloud code.

A thin Python library is in [libraries/python/](libraries/python/); libraries for other languages are not written.

## Documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v2.txt) | what the tool is, is not, and the prior-art record |
| [Specification](docs/2_Specification_v2.txt) | requirements |
| [Pseudocode](docs/3_Pseudocode_v2.txt) | algorithms in English Readable Code |
| [Architecture](docs/4_Architecture_v2.txt) | design |
| [Refinement](docs/5_Refinement_v2.txt) | test plan and gate |
| [Completion](docs/6_Completion_v2.txt) | honest status and measurements |
| [Demonstration](docs/7_Demonstration_v2.txt) | walkthrough |
| [Paper](paper/search_run_receipt_paper_v1.txt) | the announcing paper |

The family rules are in [CONSTITUTION.md](CONSTITUTION.md). This tool stands alone and shares no code with any sibling tool.

## License

Apache-2.0. See [LICENSE](LICENSE).

---

<p align="center">Part of the <strong>AIU</strong> (Artificial Intelligence University) family of open standards and tools.</p>
