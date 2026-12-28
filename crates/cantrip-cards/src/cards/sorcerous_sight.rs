use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Look at target opponent's hand. Draw a card." (CR 701.20e, 121.1): only the caster sees the hand.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::look_at_target_players_hand(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::SORCEROUS_SIGHT };
