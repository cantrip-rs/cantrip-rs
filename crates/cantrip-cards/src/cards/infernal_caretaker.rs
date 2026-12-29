use cantrip_api::*;
use cantrip_mechanics::{graveyards, morph, triggers};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, return all Zombie cards from all graveyards to their owners' hands." Every Zombie card in
/// every player's graveyard as this resolves goes to its owner's hand in one simultaneous move (CR 608.2f).
fn return_all_zombie_cards_from_all_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let zombies: Vec<ObjectId> = graveyards::cards_in_graveyards(g.state()).filter(|&card| g.chars(card).has_subtype(zombie)).collect();
    g.return_to_hand(&zombies);
    Ok(())
}

/// Morph {3}{B} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{B}")), "Morph {3}{B}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        return_all_zombie_cards_from_all_graveyards,
        "When this creature is turned face up, return all Zombie cards from all graveyards to their owners' hands.",
    )],
    ..oracle::INFERNAL_CARETAKER
};
