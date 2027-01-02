use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creature spells you cast cost {X} less to cast, where X is the amount of life you gained this turn" (CR 601.2f, 118.7a): a
/// continuous reduction of generic mana only, read as each creature spell is cast, so it follows the life gained so far this turn
/// (not fixed when this entered). Only the controller of Ezzaroot Channeler's spells, and only spells that are creatures.
fn creature_spells_cost_less_by_life_gained(
    q: &dyn Query,
    source: ObjectId,
    player: PlayerId,
    costed: Costed,
    _: &[Target],
) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) || !q.chars(spell).is(CardType::Creature) {
        return CostDelta::NONE;
    }
    CostDelta::less(q.history().life_gained(player))
}

/// "{T}: You gain 2 life." (CR 119.3): the controller gains 2 life.
pub static CARD: CardDef = CardDef {
    cost_changes: &[creature_spells_cost_less_by_life_gained],
    abilities: &[ability(cost("{T}"), effects::gain_life_amount::<2>, "{T}: You gain 2 life.")],
    ..oracle::EZZAROOT_CHANNELER
};
