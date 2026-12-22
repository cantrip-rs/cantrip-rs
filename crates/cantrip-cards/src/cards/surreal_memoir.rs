use cantrip_api::*;
use cantrip_mechanics::library::random_of;
use cantrip_oracle as oracle;

/// "Return an instant card at random from your graveyard to your hand." The card is picked from the game's random source as the
/// spell resolves, among the instant cards in your graveyard then; with none, nothing.
fn instant_at_random_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let instants: Vec<ObjectId> = g.graveyard_of(item.controller).iter().copied().filter(|&card| g.chars(card).is(CardType::Instant)).collect();
    if let Some(card) = random_of(g, &instants) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], instant_at_random_to_hand),
    rebound: true,
    ..oracle::SURREAL_MEMOIR
};
