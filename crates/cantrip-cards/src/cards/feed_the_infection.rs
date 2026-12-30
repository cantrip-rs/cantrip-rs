use cantrip_api::*;
use cantrip_mechanics::players;
use cantrip_oracle as oracle;

/// "You draw three cards and you lose 3 life." then the corrupted sentence (CR 608.2c): who has three or more poison counters is
/// asked only after the cards are drawn and the life lost.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 3);
    g.lose_life(item.controller, 3);
    g.end_sentence();
    players::corrupted_opponents_lose_life::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::FEED_THE_INFECTION
};
