use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Planeswalker spells you cast cost {1} less to cast" (CR 601.2f): only its controller's spells, judged on the spell's
/// own characteristics as it is cast, and only a planeswalker spell. The reduction is generic (CR 118.7a), so a cost with
/// no generic mana is unchanged.
fn planeswalker_spells_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Planeswalker, 1)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[planeswalker_spells_cost_one_less],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::plus_one_counter_on_each_creature_you_control,
        "When Oath of Ajani enters, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::OATH_OF_AJANI
};
