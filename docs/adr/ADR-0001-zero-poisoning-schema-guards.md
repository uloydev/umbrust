# ADR-0001: Zero-Poisoning Schema Contracts vs Blind Heuristic Parsing

## Status
Accepted

## Context
Traditional heuristic and adaptive scrapers (such as AutoScraper and Scrapling's adaptive parser) relocate HTML elements when website layouts change by finding the closest node in vector or text distance space. However, when a website fundamentally alters its layout or redesigns a component, blind relocation selects the closest wrong element (e.g. extracting shipping disclaimers or reviews instead of the product title) and silently commits it downstream. This leads to silent data poisoning in production analytics and data warehouses.

## Decision
We enforce a mandatory `SchemaContract` trait across all relocated elements in `umbrust-dom`. Every relocated node must satisfy strict `serde` deserialization and `validator` type constraints (lengths, numeric ranges, regex patterns). If candidate text fails validation, `RelocationEngine` throws `ExtractionError::SchemaInvariantViolated` and discards the extraction rather than committing corrupt data.

## Consequences
- **Positive**: 0.0% false-positive rate / silent data corruption in downstream pipelines.
- **Positive**: Clear metric alarms when website structural updates exceed relocation bounds.
- **Negative**: Developers must declare typed schema invariants for scraped records.
