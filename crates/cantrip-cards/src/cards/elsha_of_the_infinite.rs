use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "A noncreature spell" (CR 601.3): the card on top of the library as the spell it would be, if it is not a creature.
fn noncreature_spell(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    !q.chars(card).is(CardType::Creature)
}

/// "If you cast a spell this way, you may cast it as though it had flash" (CR 307.5, 702.8): a noncreature spell its controller
/// casts from the top of their library, which is the only way a card in a library can be cast.
fn noncreature_top_of_your_library_has_flash(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.state().zone(Zone::library(caster)).first().copied() == Some(spell) && noncreature_spell(q, asker, spell)
}

pub static CARD: CardDef = CardDef {
    // Prowess, "You may look at the top card of your library any time", and "You may cast noncreature spells from the top of your
    // library" (CR 401.5, 601.3), each as though it had flash (CR 307.5).
    abilities: &[triggers::PROWESS],
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(noncreature_spell, None)],
    flash_rules: &[noncreature_top_of_your_library_has_flash],
    ..oracle::ELSHA_OF_THE_INFINITE
};
