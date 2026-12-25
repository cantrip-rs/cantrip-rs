use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Spells with flash or flying" (CR 601.3): the card on top of the library as the spell it would be, either keyword enough.
fn flash_or_flying(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    let chars = q.chars(card);
    chars.has(Keyword::Flash) || chars.has(Keyword::Flying)
}

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time" (CR 401.2), and "you may cast spells with flash or flying from the top of
    // your library" (CR 601.3), at the times the card could be cast from a hand.
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(flash_or_flying, None)],
    ..oracle::ERRANT_AND_GIADA
};
