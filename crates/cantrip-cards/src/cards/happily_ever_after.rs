use cantrip_api::*;
use cantrip_mechanics::{card_types_among, effects, statics, triggers, vivid};
use cantrip_oracle as oracle;

/// "Each player gains 5 life and draws a card" (CR 119.3, 121.2c): the life at the same time, then the cards in turn order.
fn each_player_gains_five_life_and_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gains: Vec<Together> = g.state().apnap().map(|player| Together::Life { player, amount: 5 }).collect();
    g.together(&gains);
    effects::each_player_draws_a_card(g, item)
}

/// "If there are five colors among permanents you control, there are six or more card types among permanents you control and/or cards in
/// your graveyard, and your life total is greater than or equal to your starting life total" (CR 603.4, 105.2, 205.2a, 103.4): asked as the
/// upkeep begins and again as the ability resolves. The colors are the permanents' alone; the card types are counted over the permanents
/// and the graveyard together, each once.
fn every_condition_is_met(q: &dyn Query, me: &Asker) -> bool {
    let you = me.controller;
    let mut cards: Vec<ObjectId> = q.permanents_of(you).to_vec();
    cards.extend(q.graveyard_of(you));
    vivid::count(q, you) == 5 && card_types_among(q, &cards) >= 6 && statics::player_life_above_starting_life(q.state(), you) >= 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, each_player_gains_five_life_and_draws, "When this enchantment enters, each player gains 5 life and draws a card."),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_win_the_game,
            "At the beginning of your upkeep, if there are five colors among permanents you control, there are six or more card types among permanents you control and/or cards in your graveyard, and your life total is greater than or equal to your starting life total, you win the game.",
        )
        .condition(every_condition_is_met),
    ],
    ..oracle::HAPPILY_EVER_AFTER
};
