use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, foretell};
use cantrip_oracle as oracle;

/// "Each player with fewer cards in hand than the player with the most cards in hand draws cards equal to the difference." The hands
/// are compared once, as the spell resolves (it has left its caster's hand), then the players draw in turn order (CR 101.4, 121.2c).
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let hands: Vec<(PlayerId, usize)> = g.state().apnap().map(|player| (player, cards_in_hand(g, player))).collect();
    let most = hands.iter().map(|&(_, cards)| cards).max().unwrap_or(0);
    for (player, cards) in hands {
        g.draw(player, (most - cards) as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{U}")),
    ..oracle::TALES_OF_THE_ANCESTORS
};
