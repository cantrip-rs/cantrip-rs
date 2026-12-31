use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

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
        .condition(history::planeswalker_entered_under_your_control_this_turn),
    ],
    ..oracle::OATH_OF_CHANDRA
};
