use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast a nonred spell" (CR 601.2i, 603.2): a spell its controller casts that is not red. A colorless spell is
/// nonred (CR 105.2c: it has no color, so it is not red); a red-and-another-color spell is red, so it does not count.
/// The colour is read through the card's own words (CR 612.2).
fn you_cast_a_nonred_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && !q.chars(*spell).colors.has(q.words(me.source).color(Color::Red)) => Fired::PLAIN,
        _ => None,
    }
}

/// "This creature doesn't untap during your untap step." is the keyword (CR 502.3). The untap is not a choice: "you may" is not printed.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_nonred_spell),
        effects::untap_self,
        "Whenever you cast a nonred spell, untap this creature.",
    )],
    ..oracle::DWARVEN_PATROL
};
