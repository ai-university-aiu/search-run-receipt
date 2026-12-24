# Import the JSON reader - Purpose: The program speaks JSON
import json
# Import the process runner - Purpose: This library only runs the command line program
import subprocess


# Define the error class - Purpose: Carry the exit code and the message of a failed run
class SearchRunReceiptError(Exception):
    # Define the constructor - Purpose: Keep both facts
    def __init__(self, exit_code, message):
        # Pass the message to the base class - Purpose: Ordinary error printing works
        super().__init__(message)
        # Keep the exit code - Purpose: Callers tell error classes apart
        self.exit_code = exit_code


# Define the function search_run_receipt_run - Purpose: Run the program and judge nothing here
def search_run_receipt_run(arguments, program="search_run_receipt", directory=None):
    # Run the program - Purpose: Arguments are passed without a shell
    finished = subprocess.run([program, *arguments], cwd=directory, capture_output=True, text=True, encoding="utf-8")
    # Treat codes above one as errors - Purpose: Zero and one are results
    if finished.returncode not in (0, 1):
        # Raise with the program message - Purpose: The first line says what to fix
        raise SearchRunReceiptError(finished.returncode, finished.stderr.strip())
    # Return the code and the output text - Purpose: Unchanged from the program
    return finished.returncode, finished.stdout


# Define the function search_run_receipt_check - Purpose: Check a receipt, or an export against a rule
def search_run_receipt_check(receipt=None, trials=None, rule=None, declared_winner=None, program="search_run_receipt"):
    # Pair each option with its value - Purpose: Absent ones are left out
    options = [("--receipt", receipt), ("--trials", trials), ("--rule", rule), ("--declared_winner", declared_winner)]
    # Build the arguments - Purpose: The check command
    arguments = ["check", *[part for name, value in options if value is not None for part in (name, value)]]
    # Return the parsed report - Purpose: The program decides the verdict
    return json.loads(search_run_receipt_run(arguments, program)[1])


# Define the function search_run_receipt_build - Purpose: Seal a receipt and say whether the selection held
def search_run_receipt_build(trials, rule, output, declared_winner=None, program="search_run_receipt"):
    # Build the arguments - Purpose: The build command
    arguments = ["build", "--trials", trials, "--rule", rule, "--output", output]
    # Add the winner when given - Purpose: The rule may carry it instead
    arguments += [] if declared_winner is None else ["--declared_winner", declared_winner]
    # Return true when the selection is valid - Purpose: Exit code zero
    return search_run_receipt_run(arguments, program)[0] == 0
