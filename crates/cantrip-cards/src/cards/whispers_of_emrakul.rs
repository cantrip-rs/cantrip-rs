use cantrip_api::*;
use cantrip_mechanics::{delirium, effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards a card at random" (CR 701.9b), or two cards at random with delirium (CR 207.2c): the graveyard is
/// read as the spell resolves, and the discard is made once, with the count the graveyard gives then.
fn discard_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if delirium(g, item.controller) {
        effects::target_player_discards_at_random::<2>(g, item)
    } else {
        effects::target_player_discards_at_random::<1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], discard_at_random),
    ..oracle::WHISPERS_OF_EMRAKUL
};
