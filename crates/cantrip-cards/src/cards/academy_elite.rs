use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, library};
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it, where X is the number of instant and sorcery cards in all graveyards"
/// (CR 614.1c, 122.1, 108.2b): every graveyard's instant and sorcery cards, counted as this creature enters. Tokens are not
/// cards, so they are never counted (CR 111.7).
fn enters_with_a_counter_for_each_instant_and_sorcery_in_graveyards(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let game: &dyn Game = &*g;
    let count = graveyards::cards_in_graveyards(game.state()).filter(|&card| library::instant_or_sorcery_card(game, card)).count();
    entering.counters[CounterKind::PlusOne as usize] += count as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_instant_and_sorcery_in_graveyards),
    abilities: &[ability(
        cost("{2}{U}").and(remove_counters(CounterKind::PlusOne, 1)),
        effects::draw_then_discard::<1, 1>,
        "{2}{U}, Remove a +1/+1 counter from this creature: Draw a card, then discard a card.",
    )],
    ..oracle::ACADEMY_ELITE
};
