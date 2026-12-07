use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, history, triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "Creature spells you cast cost {1} less to cast." (CR 601.2f). It reduces only generic mana, and not the cost of this
/// creature's own spell, which is not on the battlefield to apply it (CR 113.6).
fn creature_spells_cost_1_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 1)
}

/// "This creature deals 2 damage to it. If a Dinosaur is dealt damage this way, this creature gets +2/+0 until end of turn."
/// (CR 120.3, 608.2c): "it" is the creature that entered, the trigger's subject; one that has left the battlefield by now is a
/// new object (CR 400.7) and takes nothing. The creatures dealt damage this way are read from the damage events the
/// instruction recorded, so prevented damage names none and redirected damage (CR 614.6, 614.9) names whoever was actually
/// dealt it, however a replacement split it. The pump needs one of them to be a Dinosaur as the layers have it after the
/// damage; "Dinosaur" is a word of this card's text (CR 612).
fn damage_it_then_pump_if_dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(entered) = item.subject.object() else { return Ok(()) };
    let before = g.history().head() as usize;
    g.damage(item.object, Target::Object(entered), 2);
    let dinosaur = g.words(item.object).subtype(Subtype::Dinosaur);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    if dealt.into_iter().any(|id| g.chars(id).has_subtype(dinosaur)) {
        effects::this_gets::<2, 0>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[creature_spells_cost_1_less],
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        damage_it_then_pump_if_dinosaur,
        "Whenever another creature you control enters, this creature deals 2 damage to it. If a Dinosaur is dealt damage this way, this creature gets +2/+0 until end of turn.",
    )],
    ..oracle::MARAUDING_RAPTOR
};
