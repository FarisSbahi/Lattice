# Contributing

Thank you for reading the Lattice specification. This is the protocol specification at v1.0, and Lattice mainnet is open. Reviews, corrections and proposals are welcome.

## Kinds of contribution

| Kind | How |
|---|---|
| Typo, broken link, unclear wording | Open a pull request directly. |
| Error in math, sizes, or byte layouts | Open an issue first with the label `correctness`, showing the calculation. Then a pull request. |
| Question about the design | Open an issue with the label `question`. |
| Change to a consensus rule, parameter, or message format | Write a Lattice Improvement Proposal (LIP). See below. |
| Security concern | If it could be exploited on mainnet, do not open a public issue. Report it privately through the security contact published in the release notes. Non-exploitable concerns can use an issue with the label `security`. |

## Issues

A good issue states:

1. Which document and section it concerns.
2. What the text says now.
3. What is wrong or missing, with a short example or calculation where possible.
4. What you suggest instead, if you have a suggestion.

## Lattice Improvement Proposals (LIPs)

Any change to a fixed parameter or a consensus rule goes through a LIP. The process is defined in [lips/LIP-0001.md](lips/LIP-0001.md). In short:

1. Open an issue describing the idea and gather feedback.
2. Copy the template from LIP-0001, write the proposal as `lips/LIP-XXXX-short-title.md`, and open a pull request. Leave the number as `XXXX`; an editor assigns one.
3. Discussion happens on the pull request. The LIP moves through the statuses defined in LIP-0001.
4. When a LIP reaches Final, the affected documents are updated in the same or a following pull request, and the change is recorded in [CHANGELOG.md](CHANGELOG.md).

## Style

* Plain English. Short sentences.
* Use MUST, SHOULD and MAY (RFC 2119) only for requirements.
* Every number must be derivable from the parameters or cite its source. Do not add measured results unless the measurement method and data are included.
* Do not add network statistics, dates, partners, or adoption claims. Network details such as endpoints and hashes belong in the release notes.
* Byte layouts give offset, size, type and meaning.
* Math may use Unicode (`⌊x⌋`, `2²⁵⁶`, `‖`) or plain text in code blocks.

## License of contributions

By contributing, you agree that your contribution is licensed under CC BY 4.0, the same license as the rest of this repository (see [LICENSE](LICENSE)).
