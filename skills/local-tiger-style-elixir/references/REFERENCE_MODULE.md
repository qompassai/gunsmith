# Tiger Style Elixir — Reference Module

Detail file for `TIGER_STYLE_ELIXIR.md`. Open when implementing or checking
the bounded-total reference, or when a worked contract example is needed.
The main guide carries the contract summary; this file carries the code.

The reference is bounded pure arithmetic, the family exercise: a total over
at most **1,024 integers**, each non-negative, with a maximum total of
**1,000,000**. It validates count first, then visits elements in order,
returning the first error encountered; the overflow check is
`value > total_max - total` *before* addition, so no intermediate value
leaves the budget. The input is not modified and no partial result is
published: the return is one tuple. Improper lists are outside the contract
(a `[integer()]` spec means a proper list). Time is O(n) with n ≤ 1,024;
auxiliary state is the accumulator — constant-sized.

`verify/0` runs the guide's own case split: 4 validation cases and 8
adversarial cases, each enforced by a match (`{:ok, ^expected} = ...`),
so a wrong result raises `MatchError` instead of printing a lie. Run it
with the code saved as `ref.ex`:

```bash
elixir -e 'Code.require_file("ref.ex"); IO.inspect(BoundedTotal.verify())'
# => :ok
```

```elixir
defmodule BoundedTotal do
  @moduledoc """
  Bounded pure arithmetic over a list of non-negative integers.

  Contract: `total/1` accepts a proper list of at most
  `ITEM_COUNT_MAX` integers, each >= 0, whose running total never
  exceeds `TOTAL_MAX`. It returns `{:ok, total}` or the first
  `{:error, reason}` encountered, visiting elements in order.
  The input is never modified and no partial result is returned.
  Improper lists are outside the contract.
  """

  @item_count_max 1_024
  @total_max 1_000_000

  @type error_reason ::
          :not_a_list
          | :total_exceeded
          | :too_many_items
          | {:invalid_item, term()}

  @spec item_count_max() :: pos_integer()
  def item_count_max, do: @item_count_max

  @spec total_max() :: pos_integer()
  def total_max, do: @total_max

  @spec total(term()) :: {:ok, non_neg_integer()} | {:error, error_reason()}
  def total(items) when is_list(items) do
    if length(items) > @item_count_max do
      {:error, :too_many_items}
    else
      Enum.reduce_while(items, {:ok, 0}, fn value, {:ok, running} ->
        cond do
          not is_integer(value) or value < 0 ->
            {:halt, {:error, {:invalid_item, value}}}

          value > @total_max - running ->
            {:halt, {:error, :total_exceeded}}

          true ->
            {:cont, {:ok, running + value}}
        end
      end)
    end
  end

  def total(_items), do: {:error, :not_a_list}

  @doc """
  Runs the module's validation and adversarial case tables.

  Returns `:ok` when every case matches; raises `MatchError` on the
  first mismatch, so the result can be trusted by a caller or a test.
  """
  @spec verify() :: :ok
  def verify do
    ok_cases = [
      {[], 0},
      {[1], 1},
      {[999_999, 1], @total_max},
      {List.duplicate(0, @item_count_max), 0}
    ]

    Enum.each(ok_cases, fn {input, expected} ->
      {:ok, ^expected} = total(input)
    end)

    error_cases = [
      {nil, :not_a_list},
      {"12", :not_a_list},
      {[true], {:invalid_item, true}},
      {[1.5], {:invalid_item, 1.5}},
      {[-1], {:invalid_item, -1}},
      {List.duplicate(0, @item_count_max + 1), :too_many_items},
      {[@total_max + 1], :total_exceeded},
      {[@total_max, 1], :total_exceeded}
    ]

    Enum.each(error_cases, fn {input, expected} ->
      {:error, ^expected} = total(input)
    end)

    :ok
  end
end
```

Run instructions and actual validation results are recorded with this
collection's validation notes. This is a deliberately small reference for
arithmetic/contracts, not a claim to implement the file, process, or OTP
policies described in the main guide.
