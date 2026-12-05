use cantrip_api::*;
use cantrip_mechanics::{triggers, vanishing};
use cantrip_oracle as oracle;

/// "Proliferate." (CR 701.34a): the ability's controller chooses any number of permanents and players with a counter -
/// this creature's time counters among them - and each chosen one gets another counter of each kind already there.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<2>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            // Any player's second spell, counted from the turn's start, so spells cast before the Whale entered count too; a
            // copy is not cast (CR 707.10), and a countered spell was cast all the same (CR 601.2i).
            triggers::A_PLAYER_CASTS_THEIR_SECOND_SPELL,
            proliferate,
            "Whenever a player casts their second spell each turn, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
        ),
    ],
    ..oracle::DREAMTIDE_WHALE
};
