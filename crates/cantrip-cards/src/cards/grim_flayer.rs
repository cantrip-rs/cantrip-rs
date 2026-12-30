use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{itself_with_delirium, plus_pt};
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, surveil 3" (CR 510.2, 701.25a): the controller looks at the top three
/// cards of their library and sorts them.
fn surveil_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        surveil_three,
        "Whenever this creature deals combat damage to a player, surveil 3.",
    )],
    // "Delirium \u{2014} This creature gets +2/+2 as long as there are four or more card types among cards in your graveyard."
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_delirium,
        plus_pt::<2, 2>,
        "Delirium \u{2014} This creature gets +2/+2 as long as there are four or more card types among cards in your graveyard.",
    )],
    ..oracle::GRIM_FLAYER
};
