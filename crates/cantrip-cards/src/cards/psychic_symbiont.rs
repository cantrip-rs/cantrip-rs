use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent discards a card and you draw a card." (CR 701.9, 121.1): the discard is the
/// target's choice; the draw is the controller's and happens after it (CR 608.2c).
fn opponent_discards_and_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<1>(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, opponent_discards_and_you_draw, "When this creature enters, target opponent discards a card and you draw a card.")
        .targets(&[targets::OPPONENT])],
    ..oracle::PSYCHIC_SYMBIONT
};
