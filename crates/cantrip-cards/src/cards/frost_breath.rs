use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Those creatures don't untap during their controller's next untap step."
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_and_keep_tapped), ..oracle::FROST_BREATH };
