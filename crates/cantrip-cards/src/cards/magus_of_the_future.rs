use cantrip_api::*;
use cantrip_mechanics::targets::filters::any;
use cantrip_oracle as oracle;

/// "Play with the top card of your library revealed" (CR 401.5), and "You may play lands and cast spells from the top of your
/// library" (CR 305.1, 601.3): any spell, cast for its mana cost, from the top card as it is.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::RevealLibraryTop, PlayRule::LibraryTopLands, PlayRule::LibraryTopSpells(any, None)],
    ..oracle::MAGUS_OF_THE_FUTURE
};
