use cantrip_api::*;
use cantrip_mechanics::effects::creatures_on_the_battlefield;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, destroy all other creatures you control. If it was kicked, destroy all other creatures instead."
/// The kicked status is the creature's own (CR 702.33d): an unkicked Giant destroys the other creatures its controller
/// controls, a kicked one every other creature, whoever controls it (CR 701.8a, 608.2c).
fn destroy_other_creatures_it_was_kicked_for(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kicked = g.obj(item.object).kicked > 0;
    let doomed: Vec<ObjectId> = creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| id != item.object && (kicked || g.controller(id) == item.controller))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{W}{W}")),
    abilities: &[triggered(
        THIS_ENTERS,
        destroy_other_creatures_it_was_kicked_for,
        "When this creature enters, destroy all other creatures you control. If it was kicked, destroy all other creatures instead.",
    )],
    ..oracle::DESOLATION_GIANT
};
