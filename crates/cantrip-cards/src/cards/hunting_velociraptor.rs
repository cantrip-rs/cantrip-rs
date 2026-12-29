use cantrip_api::*;
use cantrip_mechanics::prowl;
use cantrip_oracle as oracle;

/// "Dinosaur spells you cast" (CR 702.76a): a spell its controller casts that has the creature type as it would be cast, a word
/// of this card's text (CR 612.2), once a source of its controller's with one of that spell's creature types has dealt a
/// player combat damage this turn.
fn dinosaur_spells_that_can_prowl(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
        && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Dinosaur))
        && prowl::a_source_of_its_type_dealt_combat_damage(q, player, spell)
}

pub static CARD: CardDef = CardDef {
    spell_alternatives: &[prowl::granted(dinosaur_spells_that_can_prowl, mana("{2}{R}"), "Prowl {2}{R}")],
    ..oracle::HUNTING_VELOCIRAPTOR
};
