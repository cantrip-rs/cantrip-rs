use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Destroy all creatures your opponents control, then tap all other creatures you control" (CR 701.8a, 701.26a, 608.2c): the opponents'
/// creatures are destroyed together, then your creatures but this one are tapped together.
fn destroy_opponents_creatures_then_tap_yours(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| opponents.contains(&g.controller(id)))
        .collect();
    g.destroy_all(&doomed);
    g.end_sentence();
    let yours: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| id != item.object && g.controller(id) == item.controller)
        .collect();
    g.tap_together(&yours);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        destroy_opponents_creatures_then_tap_yours,
        "When this creature enters, if you cast it from your hand, destroy all creatures your opponents control, then tap all other creatures you control.",
    )
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::DREAD_CACODEMON
};
