use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature your opponents control." Counted as the total cost is determined (CR 601.2f):
/// the creatures on the battlefield that an opponent of the caster controls; only generic mana is reduced.
fn less_for_each_creature_your_opponents_control(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let n = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| q.state().opponents(player).any(|o| o == q.state().obj(id).controller) && q.chars(id).is(CardType::Creature))
        .count();
    CostDelta::less(n as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_creature_your_opponents_control],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_other_creature_you_control,
        "When this creature enters, put a +1/+1 counter on each other creature you control.",
    )],
    ..oracle::PRIMEVAL_PROTECTOR
};
