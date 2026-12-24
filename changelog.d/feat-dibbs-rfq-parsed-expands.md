### Added

- **DIBBS RFQ source and prior-awardee filters (Tango API 5.25.0)**: `ListDibbsRfqsOptions` gains `approved_source_cage_code`, `approved_part_number`, `reference_cage_code` and `prior_awardee_cage_code`, each taking `a|b` for several values. They need a Small plan or above; below it the API returns 403 `tier_required`.

### Changed

- **The DIBBS RFQ expands are documented**: the `details`, `approved_sources`, `reference_drawings`, `procurement_history` and `text` expands on `DibbsRfqRecord`, and each field of their records, now say what they hold and that they are served on a Small plan or above. `text.extracted_text`, the full text of the solicitation PDF, comes only from `get_dibbs_rfq`; on `list_dibbs_rfqs`, `text(*)` returns the counts and naming `extracted_text` is a 400.
