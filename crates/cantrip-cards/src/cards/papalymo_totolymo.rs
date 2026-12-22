use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, history, triggers};
use cantrip_oracle as oracle;

/// "Each opponent who lost life this turn sacrifices a creature with the greatest power among creatures they control"
/// (CR 119.3, 701.21a, 101.4): the opponents who lost life are read as the ability resolves; each, in turn order, picks among
/// their creatures tied for the greatest power, and the picks are sacrificed together.
fn sacrifice_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bled: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller && history::lost_life_this_turn(g, p)).collect();
    greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &bled).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            |g, item| effects::damage_each_opponent_and_gain_life(g, item, 1),
            "Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent and you gain 1 life.",
        ),
        ability(
            cost("{4}, {T}").and(SACRIFICE_THIS),
            sacrifice_greatest,
            "{4}, {T}, Sacrifice this creature: Each opponent who lost life this turn sacrifices a creature with the greatest power among creatures they control.",
        ),
    ],
    ..oracle::PAPALYMO_TOTOLYMO
};
