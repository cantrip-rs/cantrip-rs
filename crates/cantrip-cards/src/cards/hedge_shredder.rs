use cantrip_api::*;
use cantrip_mechanics::{crew, effects, triggers};
use cantrip_oracle as oracle;

/// "Put them onto the battlefield tapped" (CR 608.2c, 400.7): the land cards of the batch, together, under the ability's
/// controller. One that has left the graveyard since is a new object and is not put (the engine skips it).
fn put_them_onto_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<(ObjectId, PlayerId, bool)> = g.event_objects(item).iter().map(|&land| (land, item.controller, true)).collect();
    g.put_all_onto_battlefield_as(&lands)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, |g, item| effects::may_mill(g, item, 2), "Whenever this Vehicle attacks, you may mill two cards."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard_from_your_library),
            put_them_onto_the_battlefield_tapped,
            "Whenever one or more land cards are put into your graveyard from your library, put them onto the battlefield tapped.",
        )
        .once_per_batch(),
        crew::crew(1, "Crew 1"),
    ],
    ..oracle::HEDGE_SHREDDER
};
