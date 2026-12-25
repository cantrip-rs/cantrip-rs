use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Each player loses 1 life and draws a card." Both happen to each player, in turn order (CR 101.4).
fn each_player_loses_1_life_and_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_loses_life::<1>(g, item)?;
    effects::each_player_draws_a_card(g, item)
}

/// "Whenever Rankle deals combat damage to a player, choose any number —" (CR 700.2, 603.3c): each chosen mode is done once, in
/// printed order; choosing none removes the trigger from the stack.
static CHOICE: ModalDef = modes(&[
    mode(effects::each_player_discards_a_card, "Each player discards a card."),
    mode(each_player_loses_1_life_and_draws, "Each player loses 1 life and draws a card."),
    mode(effects::each_player_sacrifices_creatures::<1>, "Each player sacrifices a creature of their choice."),
])
.choose(0, 3);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        &CHOICE,
        "Whenever Rankle deals combat damage to a player, choose any number — • Each player discards a card. • Each player loses 1 life and draws a card. • Each player sacrifices a creature of their choice.",
    )],
    ..oracle::RANKLE_MASTER_OF_PRANKS
};
