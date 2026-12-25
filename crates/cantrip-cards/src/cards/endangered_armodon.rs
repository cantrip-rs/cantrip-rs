use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When you control a creature with toughness 2 or less" (CR 603.8): a creature its controller controls with toughness 2 or less,
/// as the state is now. It is a state trigger, so it fires as soon as the condition holds, including when this creature itself enters
/// with such a creature already there. An opponent's creature does not count, and toughness 3 or more does not.
fn you_control_a_creature_with_toughness_2_or_less(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Creature) && chars.toughness.is_some_and(|t| t <= 2)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(
        you_control_a_creature_with_toughness_2_or_less,
        effects::sacrifice_self,
        "When you control a creature with toughness 2 or less, sacrifice this creature.",
    )],
    ..oracle::ENDANGERED_ARMODON
};
