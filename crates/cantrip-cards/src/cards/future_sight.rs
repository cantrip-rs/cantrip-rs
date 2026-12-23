use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may play lands and cast spells from the top of your library" (CR 305.1, 601.3): the spells are cast for their mana cost,
/// any spell, from the top card as it is; this is not Bolas's Citadel's rule, which pays life instead.
fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    // "Play with the top card of your library revealed" (CR 401.5), and "You may play lands and cast spells from the top of your
    // library" (CR 305.1, 601.3).
    play_rules: &[PlayRule::RevealLibraryTop, PlayRule::LibraryTopLands, PlayRule::LibraryTopSpells(any_spell, None)],
    ..oracle::FUTURE_SIGHT
};
