use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put all cards exiled with it onto the battlefield" (CR 607.2a): every one at once, all under the control of this ability's
/// controller (CR 110.2a; the ruling, 2020-01-24), whoever owns them. The link outlives this creature (CR 113.7a).
fn put_the_exiled_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId, bool)> = g.exiled_with(g.linked(item)).into_iter().map(|card| (card, item.controller, false)).collect();
    g.put_all_onto_battlefield_as(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::exile_first_target_with_this, "Whenever this creature attacks, exile target creature card from your graveyard.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        triggered(triggers::THIS_DIES, put_the_exiled_cards, "When this creature dies, put all cards exiled with it onto the battlefield."),
    ],
    ..oracle::UNDERWORLD_SENTINEL
};
