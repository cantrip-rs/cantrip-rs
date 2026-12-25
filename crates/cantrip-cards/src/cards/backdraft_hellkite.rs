use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback
/// cost is equal to its mana cost." (CR 702.34a, 611.2c): the cards there as the ability resolves, each castable by you from the
/// graveyard this turn for its mana cost (CR 601.3). A card that leaves the graveyard is a new object without it (CR 400.7).
fn each_instant_and_sorcery_gains_flashback(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let spells: Vec<ObjectId> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| g.chars(card).is(CardType::Instant) || g.chars(card).is(CardType::Sorcery))
        .collect();
    for card in spells {
        g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, flashback: true, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        each_instant_and_sorcery_gains_flashback,
        "Whenever this creature attacks, each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.",
    )],
    ..oracle::BACKDRAFT_HELLKITE
};
