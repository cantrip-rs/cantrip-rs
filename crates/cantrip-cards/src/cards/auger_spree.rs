use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "Target creature gets +4/-4 until end of turn" (CR 611.2a, 613.4c, 704.5f): until end of turn the creature is four points bigger in power and four smaller in toughness; one left with a toughness of 0 or less is put into its owner's graveyard by state-based actions, indestructible or not.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<4, -4>), ..oracle::AUGER_SPREE };
