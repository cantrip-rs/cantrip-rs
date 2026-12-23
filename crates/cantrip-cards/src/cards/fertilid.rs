use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{1}{G}, Remove a +1/+1 counter from this creature: Target player searches their library for a basic land card, puts it
/// onto the battlefield tapped, then shuffles." (CR 701.23, 701.21a, 122.1): the targeted player searches, not the
/// controller, and chooses the card.
fn target_player_searches_for_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    lands::search_basic_land_to_battlefield(g, player, item.object, true)
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with two +1/+1 counters on it." (CR 614.1c, 122.6)
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[ability(
        cost("{1}{G}").and(remove_counters(CounterKind::PlusOne, 1)),
        target_player_searches_for_a_basic_land,
        "{1}{G}, Remove a +1/+1 counter from this creature: Target player searches their library for a basic land card, puts it onto the battlefield tapped, then shuffles.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::FERTILID
};
