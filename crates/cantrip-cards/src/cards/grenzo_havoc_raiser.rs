use cantrip_api::*;
use cantrip_mechanics::library::exile_top_may_play;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of that player's library. Until end of turn, you may cast that card and you may spend mana as though it
/// were mana of any color to cast that spell" (CR 601.3, 609.4b): the damaged player is the trigger's subject. The card is cast, never
/// played as a land, by the usual timing.
fn exile_top_of_their_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(damaged) = item.subject else { return Ok(()) };
    exile_top_may_play(g, damaged, 1, item.controller, PlayGrant { any_color: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    Ok(())
}

/// The mode is chosen as the trigger is put on the stack (CR 603.3c): goad is no choice against a player with no creature.
static MODAL: ModalDef = modes(&[
    mode(goad::goad_first_target, "Goad target creature that player controls.").targets(&[target(targets::creature_that_player_controls)]),
    mode(exile_top_of_their_library, "Exile the top card of that player's library. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        &MODAL,
        "Whenever a creature you control deals combat damage to a player, choose one \u{2014}\n\u{2022} Goad target creature that player controls.\n\u{2022} Exile the top card of that player's library. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell.",
    )],
    ..oracle::GRENZO_HAVOC_RAISER
};
