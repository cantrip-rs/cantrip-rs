use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, ninjutsu::ninjutsu, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player discards two cards." (CR 510.2, 603.2, 701.9a): the
/// damaged player (the trigger's subject) chooses two cards of their hand, all of it if they have fewer, and discards them.
fn that_player_discards_two_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        discard_chosen(g, player, item.object, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{3}{B}"),
            "Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_discards_two_cards,
            "Whenever this creature deals combat damage to a player, that player discards two cards.",
        ),
    ],
    ..oracle::OKIBA_GANG_SHINOBI
};
