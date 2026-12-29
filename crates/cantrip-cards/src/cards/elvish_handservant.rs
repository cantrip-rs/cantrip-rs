use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player casts a Giant spell" (CR 603.2, 601.2i): any player's spell that is a Giant as it is cast, a copy not cast
/// does not count. The "a [subtype] spell" word is the card's own text, so `words` reads it.
fn a_player_casts_a_giant_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).has_subtype(q.words(me.source).subtype(Subtype::Giant)) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a player casts a Giant spell, you may put a +1/+1 counter on this creature." The "may" is asked as the ability resolves
/// (CR 603.5): a declined choice puts nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_giant_spell),
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever a player casts a Giant spell, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::ELVISH_HANDSERVANT
};
