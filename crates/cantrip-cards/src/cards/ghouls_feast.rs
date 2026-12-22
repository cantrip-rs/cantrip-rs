use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Target creature gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard.
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_x_power_for_creature_cards_in_your_graveyard),
    ..oracle::GHOULS_FEAST
};
