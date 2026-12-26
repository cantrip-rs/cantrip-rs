use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::may_have_this_deal_n_damage_to_target::<1>,
        "Landfall \u{2014} Whenever a land you control enters, you may have this creature deal 1 damage to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::COSIS_RAVAGER
};
