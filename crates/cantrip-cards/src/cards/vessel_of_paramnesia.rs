use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(SACRIFICE_THIS),
        effects::target_player_mills_then_draw::<3>,
        "{U}, Sacrifice this enchantment: Target player mills three cards. Draw a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::VESSEL_OF_PARAMNESIA
};
