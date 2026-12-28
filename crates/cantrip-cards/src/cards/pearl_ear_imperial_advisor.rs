use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, modified, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an Aura spell that targets a modified permanent you control" (CR 601.2c, 603.2, 700.9): the targets as
/// the spell is cast, and the permanent as it is then, the Aura not yet attached to it.
fn you_cast_an_aura_spell_on_your_modified_permanent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).has_subtype(Subtype::Aura) => triggers::you_cast_a_spell_that_targets(q, me, event, |id| {
            targets::permanent(q, id) && q.controller(id) == me.controller && modified::is_modified(q, id)
        }),
        _ => None,
    }
}

/// Lifelink is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    cost_changes: &[affinity::enchantment_spells_you_cast_have_affinity_for_auras],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_aura_spell_on_your_modified_permanent),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast an Aura spell that targets a modified permanent you control, draw a card.",
    )],
    ..oracle::PEARL_EAR_IMPERIAL_ADVISOR
};
