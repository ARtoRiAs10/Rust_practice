Feature: Text processing
  Scenario: Word frequencies are ranked
    Given text "rust rust go"
    When frequencies are computed
    Then "rust" is first with count 2
  Scenario: Duplicate lines are removed keeping order
    Given lines a, b, a
    When dedupe runs
    Then output is a then b
  Scenario: Simple text reads easy
    Given short simple sentences
    When readability is computed
    Then the Flesch ease is at least 70
