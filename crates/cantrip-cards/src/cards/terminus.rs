use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// Miracle {W} (CR 702.94a) is the core's.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::put_all_creatures_on_the_bottom),
    miracle: Some(mana("{W}")),
    ..oracle::TERMINUS
};
