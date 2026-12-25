use cantrip_api::*;
use cantrip_mechanics::{choose, hand, select, targets};
use cantrip_oracle as oracle;

/// "Reveal your hand and discard a card of target opponent's choice. Then that player reveals their hand and discards a card of your
/// choice." (CR 608.2c, 701.9a, 701.20a): the opponent has chosen, and you have discarded, before you see their hand. An empty hand
/// on one side leaves the other side's half as it is.
fn each_discards_what_the_other_chooses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let yours = g.state().zone(Zone::hand(item.controller)).to_vec();
    g.reveal(item.controller, &yours);
    let chosen = choose::select(g, opponent, item.object, Purpose::TakeFromHand, yours, select::CARD)?;
    g.discard_revealed(&chosen);
    hand::discard_chosen_from_revealed_hand(g, item, opponent, Purpose::TakeFromHand, |_, _| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        each_discards_what_the_other_chooses,
        "{T}: Reveal your hand and discard a card of target opponent's choice. Then that player reveals their hand and discards a card of your choice. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::RAKDOS_AUGERMAGE
};
