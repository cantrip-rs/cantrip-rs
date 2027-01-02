use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Return a creature card from your graveyard to the battlefield, then return another creature card from your graveyard to
/// your hand." (CR 608.2c-d): neither is a target (the ruling); each is chosen as its part is done, so the creature
/// sacrificed to cast this may be either (the ruling). The second is another card than the first. A creature card that can't
/// enter the battlefield isn't offered for the first (CR 608.2d).
fn bones(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.graveyard_of(you).to_vec();
    let one = select::creature_cards(select::as_many_as_can(1));
    let first = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, one)?.first().copied();
    if let Some(card) = first {
        g.put_onto_battlefield(card, you, false)?;
    }
    g.end_sentence();
    let rest: Vec<ObjectId> = g.graveyard_of(you).iter().copied().filter(|&card| Some(card) != first).collect();
    let second = choose::select(g, you, item.object, Purpose::PutIntoHand, rest, select::creature_cards(select::as_many_as_can(1)))?;
    g.return_to_hand(&second);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], bones),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::BLOOD_FOR_BONES
};
