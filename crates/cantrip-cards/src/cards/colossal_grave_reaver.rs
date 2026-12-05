use cantrip_api::*;
use cantrip_mechanics::triggers::{self, THIS_ENTERS_OR_ATTACKS};
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Put one of them onto the battlefield." (CR 603.2c, 608.2h, 400.7, 110.2a): one of the creature cards of the batch that
/// triggered it, chosen as it resolves among those still in its controller's graveyard - one that has left since is a new
/// object and no longer one of them. Not optional: with any still there, one is put, under the ability's controller.
fn put_one_of_them_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let graveyard = g.state().zone(Zone::graveyard(item.controller));
    let them: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|card| graveyard.contains(card)).collect();
    let Some(&chosen) = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, them, select::cards(select::exactly(1)))?.first() else {
        return Ok(());
    };
    g.put_onto_battlefield_by(chosen, item.controller, false, item.controller)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, effects::you_mill::<3>,"Whenever this creature enters or attacks, mill three cards."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_cards_put_into_your_graveyard_from_your_library),
            put_one_of_them_onto_the_battlefield,
            "Whenever one or more creature cards are put into your graveyard from your library, put one of them onto the battlefield.",
        )
        .once_per_batch(),
    ],
    ..oracle::COLOSSAL_GRAVE_REAVER
};
