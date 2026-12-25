use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creature spells with power 4 or greater" (CR 601.3, 208.1): the card on top of the library as the spell it would be, no card
/// without a power.
fn creature_with_power_four_or_greater(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    let chars = q.chars(card);
    chars.is(CardType::Creature) && chars.power.is_some_and(|power| power >= 4)
}

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time" (CR 401.2), and "you may cast creature spells with power 4 or greater from
    // the top of your library. If you cast a creature spell this way, it gains haste until end of turn" (CR 601.3, 611.2a): every spell
    // cast this way is a creature spell, and the haste is the spell's and the creature's it becomes (CR 400.7a).
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::LibraryTopSpellsGaining(creature_with_power_four_or_greater, &[EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste]))]),
    ],
    ..oracle::THUNDERMANE_DRAGON
};
