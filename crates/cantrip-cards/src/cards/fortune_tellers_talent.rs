use cantrip_api::*;
use cantrip_mechanics::{class, targets};
use cantrip_oracle as oracle;

/// "As long as you've cast a spell this turn" (CR 601.2i, 611.3a), at level 2 and up (CR 717.2a): any spell of the controller's,
/// one cast before the Class was there included.
fn level_two_and_you_cast_a_spell_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    class::level(q, asker.source) >= 2 && q.history().casts_by(asker.controller).next().is_some()
}

pub static CARD: CardDef = CardDef {
    abilities: &[class::level_two("{3}{U}", "{3}{U}: Level 2"), class::level_three("{2}{U}", "{2}{U}: Level 3")],
    // "You may look at the top card of your library any time", and "you may play cards from the top of your library"
    // (CR 305.1, 601.3): lands and spells, at their normal times and costs.
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::While(level_two_and_you_cast_a_spell_this_turn, &[PlayRule::LibraryTopLands, PlayRule::LibraryTopSpells(targets::filters::any, None)]),
    ],
    cost_changes: &[class::spells_from_outside_your_hand_cost_two_less_at_level_three],
    ..oracle::FORTUNE_TELLERS_TALENT
};
