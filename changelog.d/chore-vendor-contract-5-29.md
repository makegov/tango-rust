### Added

- **DIBBS RFQ expands are typed**: `DibbsRfqRecord` gains `details` (`DibbsRfqDetails`), `text` (`DibbsRfqText`), `approved_sources` (`Vec<DibbsRfqApprovedSources>`), `procurement_history` (`Vec<DibbsRfqProcurementHistory>`), and `reference_drawings` (`Vec<DibbsRfqReferenceDrawings>`), typed from the API's 5.29.0 filter/shape contract. A procurement-history entry's `quantity` and `unit_cost` are decimal text (`Option<String>`), which a JSON number decodes into too, so `DibbsRfqRecord` keeps `Eq`.
- **Opportunity and notice deadline fields**: `OpportunityRecord` and `NoticeRecord` gain `deadline_suspect`, `deadline_suspect_reason`, `naics_source`, and `response_timezone`.
- **eBuy CUI fields**: `EbuyRequestRecord` gains `contains_cui` (`Option<bool>`), and the `attachments` expand (`EbuyAttachment`) gains `cui_marking` and `cui_status`.
- **Vehicle name on contracts**: the contract `vehicle` expand (`VehicleSummary`) gains `name` and `program_acronym`.

### Fixed

- **eBuy presets carry the CUI fields**: `SHAPE_EBUY_REQUESTS_MINIMAL` and `SHAPE_EBUY_REQUESTS_COMPREHENSIVE` now request `contains_cui`, and the comprehensive preset's `attachments(...)` list names `cui_status` and `cui_marking`, matching the API's default shapes, so a call with no `shape` no longer reads those fields as empty.
- **IT Dashboard presets carry the organization**: `SHAPE_ITDASHBOARD_INVESTMENTS_MINIMAL` and `SHAPE_ITDASHBOARD_INVESTMENTS_COMPREHENSIVE` now end with `organization(*)`, matching the API's default list and detail shapes they mirror, so a call with no `shape` reads `organization`.
