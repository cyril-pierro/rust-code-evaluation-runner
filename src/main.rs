
use serde::Deserialize;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

// Represents one test case from our JSON file.
#[derive(Debug, Deserialize)]
struct TestCase {
    name: String,
    input: String,
    expected: String,
}

// Represents the complete test-case collection.
fn load_test_cases(path: &str) -> Result<Vec<TestCase>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;

    let test_cases: Vec<TestCase> =
        serde_json::from_str(&contents)?;

    Ok(test_cases)
}

// Executes the Python solution and captures its output.
fn execute_solution(
    input: &str,
) -> Result<(String, f64), Box<dyn std::error::Error>> {

    let start = Instant::now();

    let mut child = Command::new("python3")
        .arg("solutions/addition.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // Send test input to the program.
    child
        .stdin
        .take()
        .ok_or("Could not open stdin")?
        .write_all(input.as_bytes())?;

    // Wait for the program and collect its output.
    let output = child.wait_with_output()?;

    let elapsed = start.elapsed().as_secs_f64() * 1000.0;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);

        return Err(format!("Program execution failed: {}", error).into());
    }

    let actual_output =
        String::from_utf8(output.stdout)?;

    Ok((actual_output.trim().to_string(), elapsed))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    println!("====================================");
    println!("     RUST CODE EVALUATION RUNNER");
    println!("====================================");

    let test_cases = load_test_cases(
        "test_cases/addition.json"
    )?;

    let mut passed = 0;
    let mut failed = 0;

    for (index, test) in test_cases.iter().enumerate() {

        println!("\nTest {}: {}", index + 1, test.name);

        match execute_solution(&test.input) {

            Ok((actual, time_ms)) => {

                if actual == test.expected {

                    println!("Status: PASSED");
                    println!("Expected: {}", test.expected);
                    println!("Actual: {}", actual);

                    passed += 1;

                } else {

                    println!("Status: FAILED");
                    println!("Expected: {}", test.expected);
                    println!("Actual: {}", actual);

                    failed += 1;
                }

                println!("Execution time: {:.3} ms", time_ms);
            }

            Err(error) => {

                println!("Status: ERROR");
                println!("Reason: {}", error);

                failed += 1;
            }
        }
    }

    let total = passed + failed;

    println!("\n====================================");
    println!("          FINAL REPORT");
    println!("====================================");

    println!("Total tests: {}", total);
    println!("Passed: {}", passed);
    println!("Failed: {}", failed);

    let score = if total > 0 {
        (passed as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    println!("Pass rate: {:.2}%", score);

    println!("====================================");

    Ok(())
}

