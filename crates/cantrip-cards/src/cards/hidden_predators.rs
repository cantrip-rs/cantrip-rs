use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_oracle as oracle;

/// "When an opponent controls a creature with power 4 or greater" (CR 603.8, 102.2), a state.
fn an_opponent_controls_a_creature_with_power_4_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    let is_one = |id: ObjectId| q.chars(id).is(CardType::Creature) && q.chars(id).power.is_some_and(|power| power >= 4);
    q.state().opponents(asker.controller).any(|p| q.permanents_of(p).into_iter().any(is_one))
}

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(
        an_opponent_controls_a_creature_with_power_4_or_greater,
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(4, 4, &[Subtype::Beast])),
        "When an opponent controls a creature with power 4 or greater, if this permanent is an enchantment, it becomes a 4/4 Beast creature.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::HIDDEN_PREDATORS
};
