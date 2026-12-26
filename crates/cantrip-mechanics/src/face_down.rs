//! Face-down spells and permanents (CR 708): what several effects make a permanent while it is face down, and the test for a
//! face-down creature spell.

use cantrip_api::*;

/// "It's a 2/2 Cyberman artifact creature": what a permanent turned face down, or put onto the battlefield face down, by an effect
/// with these words is while it is face down (CR 708.2a). It has no name, mana cost or text, and the values are its copiable ones (CR
/// 707.2); a card with morph or disguise may still be turned face up for that cost (CR 702.37e, 702.168d). Listed in the `EXTRA` of
/// Cyber Conversion, Cybership and The Cyber-Controller, which print it.
pub static CYBERMAN: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Cyberman]),
    ..intrinsic::BARE
};

/// Whether a spell, or an object entering the battlefield, is a face-down creature (CR 708.2a, 708.4): what it is face down, a
/// morphed, disguised, manifested or cloaked 2/2, and not the card underneath. A permanent on the battlefield is asked with
/// `Obj::face_down`. Dream Chisel, Kadena, Slinking Sorcerer and Panoptic Projektor ask it of a spell, Veiled Ascension of a creature
/// about to enter.
pub fn creature(q: &dyn Query, id: ObjectId) -> bool {
    is_face_down_creature(q, &q.chars(id))
}

fn is_face_down_creature(q: &dyn Query, chars: &Chars) -> bool {
    q.card(chars.card).face_down && chars.is(CardType::Creature)
}

/// Whether `spell` is the first face-down creature spell `player` casts this turn (CR 601.2f): no other was cast by them this turn,
/// before the asking permanent came to the battlefield included. Kadena, Slinking Sorcerer asks it.
pub fn first_creature_spell_you_cast_this_turn(q: &dyn Query, spell: ObjectId, player: PlayerId) -> bool {
    creature(q, spell) && !q.history().casts_by(player).any(|c| c.spell != spell && is_face_down_creature(q, &c.chars(q)))
}
