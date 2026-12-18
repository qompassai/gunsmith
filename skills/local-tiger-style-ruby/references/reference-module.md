# Tiger Style Ruby — Reference Module

Detail for `TIGER_STYLE_RUBY.md` §26: the validated `BoundedSum`
module. Open when implementing against the reference contract.

O(n), n <= 1,024; auxiliary state two integers. Validation: `ruby -c`
Syntax OK; under Ruby 3.4.10 prints `Ruby: 13 cases passed`; RuboCop
1.82 factory defaults, no offenses.

```ruby
# frozen_string_literal: true

# Bounded pure arithmetic over exact Integer items; the reference
# module for the Tiger Style Ruby guide. Items are borrowed for the
# call only: the caller must not mutate the input concurrently, and
# the module never retains or modifies it.
module BoundedSum
  ITEM_COUNT_MAX = 1024
  TOTAL_MAX = 1_000_000

  # Base class for every contract error this module raises.
  class ValidationError < StandardError; end

  # The input was not an Array at all.
  class InvalidInputError < ValidationError; end

  # An element was not a nonnegative Integer.
  class InvalidItemError < ValidationError; end

  # The input held more than ITEM_COUNT_MAX elements.
  class TooManyItemsError < ValidationError; end

  # The running total would exceed TOTAL_MAX.
  class TotalExceededError < ValidationError; end

  SUCCESS_CASES = [
    [[], 0],
    [[1], 1],
    [[999_999, 1], TOTAL_MAX],
    [Array.new(ITEM_COUNT_MAX, 0), 0]
  ].freeze

  FAILURE_CASES = [
    [nil, InvalidInputError],
    ['12', InvalidInputError],
    [[true], InvalidItemError],
    [[1.5], InvalidItemError],
    [[-1], InvalidItemError],
    [Array.new(ITEM_COUNT_MAX + 1, 0), TooManyItemsError],
    [[1_000_001], TotalExceededError],
    [[TOTAL_MAX, 1], TotalExceededError],
    [[(2**63) - 1], TotalExceededError]
  ].freeze

  module_function

  # Accept an Array of nonnegative Integers (Ruby booleans are not
  # Integers, so no special case is needed) and return the total,
  # at most TOTAL_MAX. Raises a ValidationError subclass on the
  # first contract violation, visiting elements in order.
  def bounded_sum(items)
    raise InvalidInputError, 'expected an Array' unless items.is_a?(Array)
    raise TooManyItemsError, 'item count exceeds limit' if items.size > ITEM_COUNT_MAX

    total = 0
    items.each do |value|
      check_item(value)
      raise TotalExceededError, 'total exceeds limit' if value > TOTAL_MAX - total

      total += value
    end
    total
  end

  # Run the module's own validation/adversarial split and print the
  # case count. Used when the file is executed directly.
  def self_test
    SUCCESS_CASES.each do |items, expected|
      raise 'success postcondition failed' unless bounded_sum(items) == expected
    end
    FAILURE_CASES.each do |items, error_class|
      assert_rejected(items, error_class)
    end
    puts "Ruby: #{SUCCESS_CASES.size + FAILURE_CASES.size} cases passed"
  end

  # One element of the item contract, kept separate so the main
  # method stays inside its length budget.
  def check_item(value)
    return if value.is_a?(Integer) && !value.negative?

    raise InvalidItemError, 'expected a nonnegative Integer'
  end

  # Pass only when bounded_sum rejects items with exactly the
  # expected error class; any other outcome (acceptance, or a
  # different error) fails the test by raising.
  def assert_rejected(items, error_class)
    bounded_sum(items)
    raise 'invalid request was accepted'
  rescue error_class
    nil
  end
end

BoundedSum.self_test if __FILE__ == $PROGRAM_NAME
```
