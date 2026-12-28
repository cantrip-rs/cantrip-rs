use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Each opponent loses X life, where X is the number of other attacking creatures" (CR 508.1k, 608.2h): counted as the ability
/// resolves, every attacking creature but this one, whoever controls it (the ruling), a creature put onto the battlefield
/// attacking among them.
fn each_opponent_loses_life_for_each_other_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = g.state().attackers.iter().map(|a| a.id).filter(|&id| id != item.object).filter(|&id| targets::permanent(g, id)).count();
    g.each_opponent_loses_life(item.controller, others as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            each_opponent_loses_life_for_each_other_attacker,
            "Leading from the Front \u{2014} Whenever Commissar Severina Raine attacks, each opponent loses X life, where X is the number of other attacking creatures.",
        ),
        ability(
            cost("{2}").and(sacrifice(1, targets::filters::another_creature)),
            effects::gain_life_then_draw::<2, 1>,
            "Summary Execution \u{2014} {2}, Sacrifice another creature: You gain 2 life and draw a card.",
        ),
    ],
    ..oracle::COMMISSAR_SEVERINA_RAINE
};
