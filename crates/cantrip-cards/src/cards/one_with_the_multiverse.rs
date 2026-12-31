use cantrip_api::*;
use cantrip_mechanics::targets::filters::any;
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast a spell from your hand or the top of your library without paying its mana
/// cost." (CR 118.9, 601.2b): an alternative cost this enchantment gives, for no mana (X is 0, CR 107.3b; additional costs are
/// still paid, CR 118.9d), on a spell cast from the hand or from the top of the library (by the card's own rule or any other).
/// One use a turn for each of them (`SpellAlternative::once_each_turn`; the ruling, CR 400.7); a cast from the top by the rule
/// above pays its mana cost and uses none of it.
fn once_each_of_your_turns(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    let zone = q.obj(spell).zone;
    player == asker.controller
        && q.state().turn.active == player
        && (zone == Zone::hand(player) || (zone == Zone::library(player) && q.state().library_top(player) == Some(spell)))
}

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time" (CR 401.2) and "You may play lands and cast spells from the top
    // of your library" (CR 305.1, 601.3), for their mana costs.
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopLands, PlayRule::LibraryTopSpells(any, None)],
    spell_alternatives: &[SpellAlternative {
        text: "Once during each of your turns, you may cast a spell from your hand or the top of your library without paying its mana cost.",
        applies: once_each_of_your_turns,
        once_each_turn: true,
        cost: InsteadOfManaCost::WithoutPaying,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::ONE_WITH_THE_MULTIVERSE
};
