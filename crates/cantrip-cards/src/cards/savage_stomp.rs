use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if it targets a Dinosaur you control" (CR 601.2c, 601.2f): judged once the targets are
/// announced, as the total cost is determined; generic mana only (CR 118.7a). Dinosaur is read through the words of this card's
/// text (CR 612).
fn less_for_a_dinosaur_you_control(q: &dyn Query, spell: ObjectId, caster: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let dinosaur = q.words(spell).subtype(Subtype::Dinosaur);
    let yours = targets.iter().filter_map(|t| t.object()).any(|id| q.controller(id) == caster && q.chars(id).has_subtype(dinosaur));
    if yours { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Put a +1/+1 counter on target creature you control. Then that creature fights target creature you don't control." (CR 122.1,
/// 701.14): the counter comes first, so the fight is with the power it gives (CR 608.2c). With the first target illegal nothing
/// is put on and nothing fights; with only the second illegal the counter is still put on.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL],
        fight::plus_one_counters_on_first_target_then_it_fights_second::<1>,
    ),
    own_cost_changes: &[less_for_a_dinosaur_you_control],
    ..oracle::SAVAGE_STOMP
};
