use cantrip_api::*;
use cantrip_mechanics::effects::destroy_all_artifacts_creatures_and_lands_no_regen;
use cantrip_oracle as oracle;

// "This spell can't be countered" (CR 101.2) is the core keyword `CantBeCountered`; "Destroy all artifacts, creatures, and lands.
// They can't be regenerated" is the shared `destroy_all_artifacts_creatures_and_lands_no_regen` (CR 701.19c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_artifacts_creatures_and_lands_no_regen),
    ..oracle::OBLITERATE
};
