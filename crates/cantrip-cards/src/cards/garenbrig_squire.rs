use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell that has an Adventure" (CR 603.2, 716.2a): a creature spell you cast whose card is an
/// adventurer card, whether or not it went on the adventure first. The Adventure half on the stack is an instant or sorcery spell and
/// has only its own characteristics (CR 716.3b), so it is not one (the ruling).
fn you_cast_a_creature_spell_with_an_adventure(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_spell_you_cast(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    q.card(q.chars(*spell).card).adventure.is_some().then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_an_adventure),
        effects::this_gets::<1, 1>,
        "Whenever you cast a creature spell that has an Adventure, this creature gets +1/+1 until end of turn. (It doesn't need to have gone on the adventure first.)",
    )],
    ..oracle::GARENBRIG_SQUIRE
};
