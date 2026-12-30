use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 8 life." (CR 119.3); convoke is the `convoke` field (CR 702.51).
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::gain_life_amount::<8>), ..oracle::MEDITATION_PUZZLE };
