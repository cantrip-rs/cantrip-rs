use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever the first noncreature spell of a turn is cast" (CR 603.2, 601.2i): any player's, this creature's controller included, and
/// no other noncreature spell was cast this turn by anyone, one cast before this creature entered counting too. The spell is the
/// trigger's subject ("that spell").
fn first_noncreature_spell_of_the_turn(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. }
            if !q.chars(*spell).is(CardType::Creature)
                && !q.history().casts().any(|c| c.spell != *spell && !c.is(CardType::Creature)) =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, first_noncreature_spell_of_the_turn),
        effects::counter_subject_spell,
        "Whenever the first noncreature spell of a turn is cast, counter that spell.",
    )],
    ..oracle::NULLSTONE_GARGOYLE
};
