use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, each_discards_cards, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards." Overloaded (CR 702.96a), "each player" discards two cards instead (CR 101.4): in
/// turn order from the active player, each still in the game chooses two cards from their hand (all of it if fewer) and they are
/// discarded together (CR 701.9). A target that has become illegal makes the spell do nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.way == WAY_OVERLOAD {
        let players: Vec<PlayerId> = g.state().apnap().collect();
        each_discards_cards(g, &players, item.object, 2)?;
    } else if let Some(player) = targets::player(g, item, 0) {
        discard_chosen(g, player, item.object, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    overload: Some(mana("{1}{B}")),
    ..oracle::MIND_RAKE
};
