use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Face-down creature spells you cast cost {1} less to cast" (CR 601.2f, 118.7a, 708.4): a creature spell its controller casts
/// face down. A manifested card is not cast (the ruling).
fn face_down_creature_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match cost_reduction::face_down_spell(q, costed) {
        Some(_) => cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 1),
        None => CostDelta::NONE,
    }
}

/// "Turn this enchantment face down. (It becomes a 2/2 creature.)" (CR 708.2a): it has no morph cost, so nothing of its own turns
/// it face up again (the ruling).
fn turn_this_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bare = g.card_id(&intrinsic::MORPHED);
    g.turn_face_down(&[item.object], bare);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[face_down_creature_spells_cost_less],
    abilities: &[ability(cost("{1}{G}"), turn_this_face_down, "{1}{G}: Turn this enchantment face down.")],
    ..oracle::OBSCURING_AETHER
};
