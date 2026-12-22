use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        effects::return_first_target_to_hand,
        "{T}, Sacrifice this creature: Return target enchantment card from your graveyard to your hand.",
    )
    .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::TRAGIC_POET
};
