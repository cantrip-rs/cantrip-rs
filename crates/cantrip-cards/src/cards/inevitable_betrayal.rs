use cantrip_api::*;
use cantrip_mechanics::{library, select, suspend, targets};
use cantrip_oracle as oracle;

/// "Search target opponent's library for a creature card and put that card onto the battlefield under your control. Then that
/// player shuffles." (CR 701.23a, 701.23b).
fn take_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::take_from_target_players_library_onto_battlefield(g, item, select::CREATURE_CARD)
}

/// It has no mana cost, so it can't be cast but by suspend (CR 202.1b, 702.62a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], take_a_creature),
    abilities: &[suspend::ability(mana("{1}{U}{U}"), "Suspend 3\u{2014}{1}{U}{U}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{U}{U}") }),
    ..oracle::INEVITABLE_BETRAYAL
};
