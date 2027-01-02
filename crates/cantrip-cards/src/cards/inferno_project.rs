use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it, where X is the total mana value of instant and sorcery cards in your
/// graveyard" (CR 614.1c, 122.1, 202.3, 108.3): the cards of this creature's controller's graveyard that are instants or
/// sorceries, summed by mana value as the creature enters. Tokens are not cards, so they are never counted (CR 111.7).
fn enters_with_a_counter_for_each_mana_value_of_instant_and_sorcery_in_your_graveyard(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let game: &dyn Game = &*g;
    let x: u32 = game
        .state()
        .graveyard_cards(entering.controller)
        .filter(|&card| library::instant_or_sorcery_card(game, card))
        .map(|card| game.mana_value(card))
        .sum();
    entering.counters[CounterKind::PlusOne as usize] += x as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_mana_value_of_instant_and_sorcery_in_your_graveyard),
    ..oracle::INFERNO_PROJECT
};
