use cantrip_api::*;
use cantrip_mechanics::{double, effects, targets};
use cantrip_oracle as oracle;

/// "Double target player's life total. Shuffle Beacon of Immortality into its owner's library." (CR 701.10d, 119.3, 701.24a):
/// a negative total goes twice as low, and a Beacon that doesn't resolve goes to the graveyard (the rulings).
fn beacon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        double::life_total(g, player);
    }
    g.end_sentence();
    effects::shuffle_this_into_its_owners_library(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], beacon), ..oracle::BEACON_OF_IMMORTALITY };
