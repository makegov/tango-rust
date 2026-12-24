### Added

- **DIBBS RFQ expands are typed**: `DibbsRfqRecord` gains `details` (`DibbsRfqDetails`), `text` (`DibbsRfqText`), `approved_sources` (`Vec<DibbsRfqApprovedSources>`), `procurement_history` (`Vec<DibbsRfqProcurementHistory>`), and `reference_drawings` (`Vec<DibbsRfqReferenceDrawings>`), typed from the API's 5.29.0 filter/shape contract.
- **Opportunity and notice deadline fields**: `OpportunityRecord` and `NoticeRecord` gain `deadline_suspect`, `deadline_suspect_reason`, `naics_source`, and `response_timezone`.
- **eBuy CUI fields**: `EbuyRequestRecord` gains `contains_cui` (`Option<bool>`), and the `attachments` expand (`EbuyAttachment`) gains `cui_marking` and `cui_status`.
- **Vehicle name on contracts**: the contract `vehicle` expand (`VehicleSummary`) gains `name` and `program_acronym`.

### Breaking

- **`DibbsRfqRecord` no longer implements `Eq`**: its new `procurement_history` expand carries `quantity` and `unit_cost` as `f64`, so the record keeps `PartialEq` only.
