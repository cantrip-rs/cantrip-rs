use cantrip_api::*;
use cantrip_mechanics::{sunburst, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color. When you next cast an artifact spell this turn, that spell gains sunburst." (CR 605.1a,
/// 603.7b): adding the mana and setting up the delayed ability are one resolution of a mana ability. The delayed ability
/// triggers on the next artifact spell its controller casts this turn, whether or not this mana paid for it.
fn add_and_watch_for_the_next_artifact_spell(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    // The color was named as the ability was activated (CR 106.5).
    let Some(color) = color else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    let this = g.card_id(&CARD);
    g.delayed_trigger(DelayedWhen::NextThisTurn, asker.source, asker.controller, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

/// "That spell gains sunburst" (CR 702.44a, 613.1f): the spell has it, and so does the permanent it becomes (CR 400.7a),
/// each instance applying separately (CR 702.44d).
fn that_spell_gains_sunburst(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    g.add_effect(item.object, spell, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 1)), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_any_color(1).by(add_and_watch_for_the_next_artifact_spell),
        "{T}: Add one mana of any color. When you next cast an artifact spell this turn, that spell gains sunburst.",
    )],
    delayed: &[
        triggered(triggers::ARTIFACT_SPELL_YOU_CAST, that_spell_gains_sunburst, "When you next cast an artifact spell this turn, that spell gains sunburst."),
        sunburst::GIVEN,
    ],
    ..oracle::SOLAR_ARRAY
};
