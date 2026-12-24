# Import the path tools - Purpose: Find the cases
import pathlib
# Import the module search path - Purpose: Load the library beside this file
import sys
# Import the test framework - Purpose: Part of the standard library
import unittest

# Name this folder - Purpose: The library lives here
HERE = pathlib.Path(__file__).resolve().parent
# Add it to the search path - Purpose: Works with isolated mode too
sys.path.insert(0, str(HERE))
# Import the library - Purpose: The code under test
import search_run_receipt as library

# Name the repository root - Purpose: Two levels up
ROOT = HERE.parent.parent


# Define the test class - Purpose: The shared example suite
class Conformance(unittest.TestCase):
    # Define the test - Purpose: Identical answers to the core
    def test_every_case(self):
        # Name the program - Purpose: The debug build
        program = str(ROOT / "target" / "debug" / "search_run_receipt")
        # Visit each case - Purpose: All must pass
        for case in sorted((ROOT / "conformance" / "cases").iterdir()):
            # Read the expected code - Purpose: A number
            code = int((case / "expected_exit_code.txt").read_text())
            # Read the arguments - Purpose: One per line
            arguments = (case / "arguments.txt").read_text().splitlines()
            # Run within a sub test - Purpose: Name the failing case
            with self.subTest(case=case.name):
                # Handle error cases - Purpose: The library raises for them
                if code > 1:
                    # Expect the raise - Purpose: With the same code
                    with self.assertRaises(library.SearchRunReceiptError) as raised:
                        # Run the program - Purpose: It fails
                        library.search_run_receipt_run(arguments, program, ROOT / "conformance")
                    # Compare the code - Purpose: Unchanged
                    self.assertEqual(raised.exception.exit_code, code)
                # Handle result cases - Purpose: Zero and one give output
                else:
                    # Run the program - Purpose: It gives a result
                    found = library.search_run_receipt_run(arguments, program, ROOT / "conformance")
                    # Compare code and bytes - Purpose: Identical
                    self.assertEqual(found, (code, (case / "expected_output.txt").read_text(encoding="utf-8")))


# Run the tests when executed - Purpose: One command
if __name__ == "__main__":
    # Start the runner - Purpose: Standard behavior
    unittest.main()
