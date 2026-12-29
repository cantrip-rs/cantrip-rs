use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "{T}: Exile the top card of target player's library. If it's a land card, you gain 1 life." (CR 701.13a): the
/// card is looked at once it is in exile (CR 608.2c). With an empty library nothing is exiled and no life is gained.
fn exile_the_top_card_of_target_player_and_gain_life_if_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let top = top_of_library(g, player, 1);
    let exiled = g.exile_all(&top);
    if exiled.iter().any(|&card| g.chars(card).is(CardType::Land)) {
        g.gain_life(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, exile_the_top_card_of_target_player_and_gain_life_if_land, "{T}: Exile the top card of target player's library. If it's a land card, you gain 1 life.")
            .targets(&[targets::PLAYER]),
        // "Landfall — Whenever a land you control enters, you may untap this creature." (CR 603.2): the shared may-untap effect,
        // asked as the trigger resolves; declining leaves it tapped.
        triggered(triggers::LANDFALL, effects::may_untap_self, "Landfall \u{2014} Whenever a land you control enters, you may untap this creature."),
    ],
    ..oracle::SCRIB_NIBBLERS
};
