use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards, mills a card, and loses 1 life. You gain 1 life." (CR 701.9a, 701.17a, 119.3): the target
/// discards, mills one, and loses one life, then the controller gains one life in the second sentence. The spell has one target,
/// so if the target is no longer legal as it resolves nothing happens, and the controller does not gain life (CR 608.2b).
fn target_opponent_discards_mills_and_loses_one_you_gain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<2>(g, item)?;
    if let Some(player) = targets::player(g, item, 0) {
        g.mill(player, 1);
        g.lose_life(player, 1);
        g.end_sentence();
        g.gain_life(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], target_opponent_discards_mills_and_loses_one_you_gain_one),
    ..oracle::MIND_DRAIN
};
