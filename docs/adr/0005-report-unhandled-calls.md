# ADR 5: A call nobody handles is reported

Status: Accepted (2026-12-31).

This records how the code already works at c43dc2d.

## Context

A new game calls many functions the runtime does not know. If such a call passes silently, the game seems to run and the fault shows up much later, somewhere else.

## Decision

- A handler returns `None` for a call it does not understand. The call then ends in `Runtime::skip`, which counts it by name in `Runtime::unhandled`.
- The script goes on. If the call is known to return a value, 0 is pushed so that the script's stack stays right. The call still counts as not handled.
- A call that really needs nothing here is listed in the game's `nothing_to_do`, or handled with a comment that says why. Only then does it count as carried out.
- Nothing is handled just to make it leave the list.

## Consequences

- The list that `silky-run snap` prints at the end is the to-do list for a game.
- Going on after an unknown call means a run can reach the ending with calls missing. "It runs" is not enough; the list has to be read.
- The rule depends on each handler. A catch-all arm that ends in "done" hides unknown sub commands, so handlers should match the ones they know and return `None` for the rest.
- `returns_value` has to be right even for commands that are not handled yet.
