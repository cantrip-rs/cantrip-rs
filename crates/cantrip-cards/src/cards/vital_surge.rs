use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 3 life" (CR 119.3), whichever spell has the text (CR 702.47c).
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::gain_three_life), splice: Some(Splice::onto_arcane(cost("{1}{G}"))), ..oracle::VITAL_SURGE };
