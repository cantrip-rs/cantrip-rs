use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If a planeswalker entered the battlefield under your control this turn" (CR 603.4, an intervening "if"): as it entered,
/// whatever has happened to it since, and whether or not this was on the battlefield then (the ruling).
fn a_planeswalker_entered_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().entered().any(|e| e.controller == asker.controller && e.is(CardType::Planeswalker))
}

fn two_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::damage_first_target::<3>, "When Oath of Chandra enters, it deals 3 damage to target creature an opponent controls.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(
            triggers::EACH_END_STEP,
            two_to_each_opponent,
            "At the beginning of each end step, if a planeswalker entered the battlefield under your control this turn, Oath of Chandra deals 2 damage to each opponent.",
        )
        .condition(a_planeswalker_entered_this_turn),
    ],
    ..oracle::OATH_OF_CHANDRA
};
