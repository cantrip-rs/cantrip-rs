use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Until end of turn, creatures you control have base power and toughness X/X, where X is the number of cards you own in exile
/// and in your graveyard that are instant cards, are sorcery cards, and/or have an Adventure" (CR 613.4b, 611.2a, 608.2h): X is
/// counted as the spell resolves. Cards you own in exile are in your exile zone, and the graveyard is yours too; the
/// copy a prepared permanent's controller has in exile (CR 723.3c) is no card (CR 108.2). The count is
/// handed to the shared base-P/T effect through a copy of the stack item, whose `x` it reads.
fn creatures_you_control_are_x_x_for_your_instants_sorceries_and_adventures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = g.state().zone(Zone::exile(you)).iter().copied().filter(|&id| g.obj(id).is_card());
    let owned: Vec<ObjectId> = g.state().graveyard_cards(you).chain(exiled).collect();
    let x = owned
        .into_iter()
        .filter(|&card| g.chars(card).is(CardType::Instant) || g.chars(card).is(CardType::Sorcery) || library::card_has_an_adventure(g, card))
        .count();
    let mut sized = *item;
    sized.x = x as u32;
    effects::creatures_you_control_have_base_pt_x(g, &sized)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], creatures_you_control_are_x_x_for_your_instants_sorceries_and_adventures),
    ..oracle::CANDLEKEEP_INSPIRATION
};
