use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When an opponent casts a creature spell with flying" (CR 603.2, 601.2i): `triggers::opponent_casts_creature_spell`, of a spell
/// that has flying as it stands on the stack.
fn an_opponent_casts_a_creature_spell_with_flying(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).has(Keyword::Flying) => triggers::opponent_casts_creature_spell(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, an_opponent_casts_a_creature_spell_with_flying),
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(3, 5, &[Subtype::Spider]).with(&[Keyword::Reach])),
        "When an opponent casts a creature spell with flying, if this permanent is an enchantment, it becomes a 3/5 Spider creature with reach. (It can block creatures with flying.)",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::HIDDEN_SPIDER
};
