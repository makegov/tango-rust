### Added

- **eLibrary contract status fields**: `GsaElibraryContractRecord` and the `gsa_elibrary` expand (`IDVGsaElibrary`) gain `active`, `listed`, `delisted_on`, and `current_option_period_end_date` (Tango API 5.27.0), and `SHAPE_GSA_ELIBRARY_CONTRACTS_MINIMAL` requests all four.
- **`active` and `delisted` filters on `ListGsaElibraryContractsOptions`**: `Option<bool>` filters on contract status.

### Changed

- **`list_gsa_elibrary_contracts` and `iterate_gsa_elibrary_contracts` return only active contracts by default**: the API now hides contracts GSA has delisted or whose current option period has ended; set `active` or `delisted` to replace that default. `get_gsa_elibrary_contract` still returns any contract by uuid.
