use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature becomes black, gets +1/-1, and gains '{B}: Regenerate this creature.'" (CR 611.2a, 613.1e,
/// 613.4c, 613.1f): one instruction (CR 608.2c) of continuous effects on the first target. The color lasts until the cleanup step,
/// unlike `target_becomes_color`, which is indefinite; the +1/-1 is `target_creature_gets`; the granted ability is the card's delayed
/// ability 0 (`first_target_gains_its_delayed_ability_until_end_of_turn`). With the target gone, nothing happens (CR 608.2b).
fn target_becomes_black_gets_plus_one_minus_one_and_gains_regenerate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = g.words(item.object).colors(ColorSet::of(Color::Black));
    g.one_instruction(&mut |g| {
        g.add_effect(item.object, creature, EffectKind::SetColors(colors), Duration::EndOfTurn);
        effects::target_creature_gets::<1, -1>(g, item)?;
        delayed::first_target_gains_its_delayed_ability_until_end_of_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_becomes_black_gets_plus_one_minus_one_and_gains_regenerate),
    delayed: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    ..oracle::DEFILING_TEARS
};
