use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Return all Zombie creature cards from your graveyard to the battlefield tapped, then destroy all Humans." (CR 608.2c): the
/// Zombie creature cards in your graveyard enter together, tapped, under your control (CR 110.2a, 603.6a); then every Human,
/// the ones that just came back included, is destroyed at once, whoever controls it (CR 701.8a). Both words are read through
/// this spell's text (CR 612.2).
fn return_zombies_then_destroy_humans(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let zombies: Vec<(ObjectId, PlayerId, bool)> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| g.chars(card).is(CardType::Creature) && g.chars(card).has_subtype(zombie))
        .map(|card| (card, you, true))
        .collect();
    g.put_all_onto_battlefield_as(&zombies)?;
    g.end_sentence();
    effects::destroy_all_of_subtype::<{ lands::sub(Subtype::Human) }>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_zombies_then_destroy_humans), ..oracle::ZOMBIE_APOCALYPSE };
