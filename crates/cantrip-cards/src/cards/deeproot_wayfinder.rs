use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT};
use cantrip_oracle as oracle;

/// "Surveil 1, then you may return a land card from your graveyard to the battlefield tapped." (CR 701.25, 608.2c, 608.2d): the
/// card is chosen after the surveil from the whole graveyard, one just put there included; it is not a target (the ruling).
fn surveil_then_may_return_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 1)?;
    g.end_sentence();
    library::put_a_card_from_your_graveyard_onto_the_battlefield(g, item, select::land_cards(select::up_to(1)), true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
        surveil_then_may_return_a_land,
        "Whenever this creature deals combat damage to a player or battle, surveil 1, then you may return a land card from your graveyard to the battlefield tapped.",
    )],
    ..oracle::DEEPROOT_WAYFINDER
};
