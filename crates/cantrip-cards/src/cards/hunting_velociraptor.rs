use cantrip_api::*;
use cantrip_mechanics::prowl;
use cantrip_oracle as oracle;

/// "Dinosaur spells you cast" (CR 702.76a): a spell its controller casts that has the creature type as it would be cast, a word
/// of this card's text (CR 612.2).
fn dinosaur_spells_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Dinosaur))
}

pub static CARD: CardDef = CardDef {
    spell_alternatives: &[prowl::granted(dinosaur_spells_you_cast, mana("{2}{R}"), "Prowl {2}{R}")],
    ..oracle::HUNTING_VELOCIRAPTOR
};
