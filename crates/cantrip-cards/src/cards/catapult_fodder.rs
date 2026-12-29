use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control three or more creatures that each have toughness greater than their power" (CR 603.4): each creature is
/// judged on its own power and toughness, as the trigger event happens and again as the ability resolves.
fn three_creatures_with_toughness_greater_than_power(q: &dyn Query, asker: &Asker) -> bool {
    let toughness_is_greater = |id: ObjectId| {
        let c = q.chars(id);
        c.is(CardType::Creature) && c.toughness.unwrap_or(0) > c.power.unwrap_or(0)
    };
    q.permanents_of(asker.controller).into_iter().filter(|&id| toughness_is_greater(id)).count() >= 3
}

/// "Target opponent loses life equal to the sacrificed creature's toughness." (CR 608.2h, 119.3, 107.1b): as the creature last
/// existed on the battlefield; a toughness of 0 or less loses nothing.
fn opponent_loses_the_sacrificed_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let toughness = g.cost_objects(item).first().map_or(0, |&object| g.chars(object).toughness.unwrap_or(0));
    g.lose_life(opponent, toughness.max(0));
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP).and(sacrifice(1, targets::filters::another_creature)),
        opponent_loses_the_sacrificed_toughness,
        "{2}{B}, {T}, Sacrifice another creature: Target opponent loses life equal to the sacrificed creature's toughness.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::CATAPULT_CAPTAIN
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::transform_self,
        "At the beginning of combat on your turn, if you control three or more creatures that each have toughness greater than their power, transform this creature.",
    )
    .condition(three_creatures_with_toughness_greater_than_power)],
    back: Some(&BACK),
    ..oracle::CATAPULT_FODDER
};
