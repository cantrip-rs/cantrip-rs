use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "Target creature gets -11/-11 until end of turn" (CR 611.2a, 613.4c, 704.5f): both numbers fall by eleven until end of turn; a creature left with a toughness of 0 or less is put into its owner's graveyard by state-based actions, indestructible or not.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-11, -11>), ..oracle::EYES_OF_THE_BEHOLDER };
