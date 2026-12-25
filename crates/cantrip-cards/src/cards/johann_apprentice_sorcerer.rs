use cantrip_api::*;
use cantrip_mechanics::{history, library};
use cantrip_oracle as oracle;

/// "Once each turn" (CR 601.3): this ability has made no cast this turn, asked of the history
/// (`history::permission_used_this_turn`), on any player's turn; there is no marker of the card's own.
fn not_yet_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    !history::permission_used_this_turn(q, asker)
}

/// The rule "you may cast an instant or sorcery spell from the top of your library", while it has not been used this turn.
static TOP_INSTANT_OR_SORCERY: &[PlayRule] = &[PlayRule::LibraryTopSpells(library::instant_or_sorcery_spell, None)];

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time" (CR 401.2), and "once each turn, you may cast an instant or sorcery
    // spell from the top of your library" (CR 601.3).
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::While(not_yet_this_turn, TOP_INSTANT_OR_SORCERY)],
    ..oracle::JOHANN_APPRENTICE_SORCERER
};
