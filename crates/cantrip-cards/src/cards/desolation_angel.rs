use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, destroy all lands you control. If it was kicked, destroy all lands instead." The kicked
/// status is the creature's own (CR 702.33d): an unkicked Angel destroys the lands its controller controls, a kicked one
/// every land on the battlefield, whoever controls it (CR 701.8a, 608.2c).
fn destroy_lands_it_was_kicked_for(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kicked = g.obj(item.object).kicked > 0;
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Land) && (kicked || g.controller(id) == item.controller))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{W}{W}")),
    abilities: &[triggered(
        THIS_ENTERS,
        destroy_lands_it_was_kicked_for,
        "When this creature enters, destroy all lands you control. If it was kicked, destroy all lands instead.",
    )],
    ..oracle::DESOLATION_ANGEL
};
