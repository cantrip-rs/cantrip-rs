use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "Target creature gets -4/-2 until end of turn" (CR 611.2a, 613.4c, 704.5f): until end of turn the power falls by four and the toughness by two; a creature left with a toughness of 0 or less (toughness 2 or less to begin with) is put into its owner's graveyard by state-based actions, indestructible or not.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-4, -2>), ..oracle::FATAL_FUMES };
