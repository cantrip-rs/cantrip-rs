use cantrip_api::*;
use cantrip_mechanics::{flashback, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile up to one target card from a graveyard. Create a 2/2 black Zombie creature token with decayed." With no target chosen the
/// Zombie is still made; with a target that has become illegal nothing is (CR 608.2b).
fn rotten_reunion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::exile_target(g, item, 0);
    tokens::create_a_decayed_zombie(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to_one(targets::CARD_IN_A_GRAVEYARD.filter)], rotten_reunion),
    ways: &[flashback::way(cost("{1}{B}"), "Flashback {1}{B}")],
    ..oracle::ROTTEN_REUNION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
