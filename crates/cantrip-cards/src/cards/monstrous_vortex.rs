use cantrip_api::*;
use cantrip_mechanics::{discover, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with power 5 or greater" (CR 603.2, 601.2i): a creature spell you cast whose power, as it is
/// on the stack, is 5 or more.
fn you_cast_creature_spell_with_power_five_or_greater(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_spell_you_cast(q, asker, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    q.chars(*spell).power.is_some_and(|power| power >= 5).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_creature_spell_with_power_five_or_greater),
        discover::discover_that_spells_mana_value,
        "Whenever you cast a creature spell with power 5 or greater, discover X, where X is that spell's mana value.",
    )],
    ..oracle::MONSTROUS_VORTEX
};
