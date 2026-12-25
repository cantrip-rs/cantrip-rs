use cantrip_api::*;
use cantrip_mechanics::{copy, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell that doesn't share a creature type with a creature you control or a creature card in your
/// graveyard" (CR 603.2, 205.3m): compared as the spell is cast, Volo himself among the creatures; no intervening "if" (CR 603.4).
fn creature_spell_of_a_new_type(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_a_spell_about_it(q, me, event)?;
    let Event::SpellCast { spell, .. } = *event else { return None };
    let cast = q.chars(spell);
    let shares = |&id: &ObjectId| q.chars(id).is(CardType::Creature) && statics::shares_creature_type(cast.subtypes, q.chars(id).subtypes);
    let shared = q.permanents_of(me.controller).iter().any(shares) || q.graveyard_of(me.controller).iter().any(shares);
    (cast.is(CardType::Creature) && !shared).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, creature_spell_of_a_new_type),
        copy::copy_that_spell,
        "Whenever you cast a creature spell that doesn't share a creature type with a creature you control or a creature card in your graveyard, copy that spell. (A copy of a creature spell becomes a token.)",
    )],
    ..oracle::VOLO_GUIDE_TO_MONSTERS
};
