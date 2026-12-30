use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -4/-0 until end of turn." (CR 611.2c, 611.2a): the creatures are the ones on the
/// battlefield as this resolves, so a creature an opponent puts onto the battlefield later this turn is not pumped.
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::creatures_your_opponents_control_get::<-4, 0>), ..oracle::HYSTERICAL_BLINDNESS };
