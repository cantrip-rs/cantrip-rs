use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_delirium, plus_pt};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, surveil 3" (CR 510.2, 701.25), and Delirium (CR 207.2c, 613.4c).
/// Trample is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::surveil(g, item, 3),
        "Whenever this creature deals combat damage to a player, surveil 3.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_delirium,
        plus_pt::<2, 2>,
        "Delirium \u{2014} This creature gets +2/+2 as long as there are four or more card types among cards in your graveyard.",
    )],
    ..oracle::GRIM_FLAYER
};
