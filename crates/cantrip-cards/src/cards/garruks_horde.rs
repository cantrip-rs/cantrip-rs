use cantrip_api::*;
use cantrip_mechanics::targets::filters::creature;
use cantrip_oracle as oracle;

/// "Play with the top card of your library revealed" (CR 401.5), and "You may cast creature spells from the top of your library"
/// (CR 601.3): only a creature card, cast for its mana cost, at the time its own timing allows. Trample comes from the JSON.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::RevealLibraryTop, PlayRule::LibraryTopSpells(creature, None)],
    ..oracle::GARRUKS_HORDE
};
