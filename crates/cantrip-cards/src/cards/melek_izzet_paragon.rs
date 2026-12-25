use cantrip_api::*;
use cantrip_mechanics::{copy, library, triggers, zone_cast_from};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell from your library" (CR 601.2a, 603.2, 109.5): the spell's caster is Melek's
/// controller and it was cast from a library, their own (a card is in its owner's library, CR 400.3), whatever let them.
fn you_cast_an_instant_or_sorcery_from_your_library(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_instant_or_sorcery(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    (zone_cast_from(q, *spell) == Some(ZoneKind::Library) && q.obj(*spell).owner == me.controller).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    // "Play with the top card of your library revealed" (CR 401.6), and "you may cast instant and sorcery spells from the top of your
    // library" (CR 601.3).
    play_rules: &[PlayRule::RevealLibraryTop, PlayRule::LibraryTopSpells(library::instant_or_sorcery_spell, None)],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_instant_or_sorcery_from_your_library),
        copy::copy_the_cast_spell,
        "Whenever you cast an instant or sorcery spell from your library, copy it. You may choose new targets for the copy.",
    )],
    ..oracle::MELEK_IZZET_PARAGON
};
