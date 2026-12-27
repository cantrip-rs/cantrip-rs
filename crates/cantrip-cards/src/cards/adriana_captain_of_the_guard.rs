use cantrip_api::*;
use cantrip_mechanics::melee;
use cantrip_oracle as oracle;

/// "Melee" (CR 702.121a) and "Other creatures you control have melee." (CR 613.1f), through the shared `melee::OTHER_CREATURES_HAVE`,
/// which grants this card's delayed ability 0.
pub static CARD: CardDef = CardDef {
    abilities: &[melee::TRIGGER],
    delayed: &[melee::TRIGGER],
    statics: &[melee::OTHER_CREATURES_HAVE],
    ..oracle::ADRIANA_CAPTAIN_OF_THE_GUARD
};
