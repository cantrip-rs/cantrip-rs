use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, triggers};
use cantrip_oracle as oracle;

/// "If you had another creature enter the battlefield under your control last turn" (CR 603.6a): a permanent that entered as a
/// creature under your control in the turn just ended, whoever's it was, wherever it is now (the rulings of 2014-02-01).
fn another_creature_entered_under_your_control_last_turn(q: &dyn Query, asker: &Asker) -> bool {
    let last_turn = q.state().turn.number.saturating_sub(1);
    q.history().all().iter().any(|r| {
        r.turn == last_turn
            && matches!(&r.event, Event::Entered { permanent, controller, types, .. }
                if *permanent != asker.source && *controller == asker.controller && types.has(CardType::Creature))
    })
}

/// "At the beginning of each upkeep, if you had another creature enter the battlefield under your control last turn, draw a card."
/// The intervening "if" is asked as each upkeep begins and again as the ability resolves (CR 603.4), of the previous turn's history.
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::White as u8) | (1 << Color::Blue as u8) }, 7>(
        "As long as your devotion to white and blue is less than seven, Ephara isn't a creature.",
    )],
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        |g, item| effects::draw(g, item, 1),
        "At the beginning of each upkeep, if you had another creature enter the battlefield under your control last turn, draw a card.",
    )
    .condition(another_creature_entered_under_your_control_last_turn)],
    ..oracle::EPHARA_GOD_OF_THE_POLIS
};
