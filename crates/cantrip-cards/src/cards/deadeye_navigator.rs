use cantrip_api::*;
use cantrip_mechanics::{soulbond, statics};
use cantrip_oracle as oracle;

/// "Exile this creature, then return it to the battlefield under your control" (CR 701.13, 400.7, 110.2a): the creature is
/// exiled and comes back as a new object under the ability's controller, the player who activated it (CR 602.2). Nothing if
/// it has left the battlefield already, since the new object is not the one the ability means (CR 400.7). A token that is
/// exiled ceases to exist and does not return (CR 111.7).
fn exile_then_return_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) {
        return Ok(());
    }
    let returning: Vec<(ObjectId, PlayerId)> = g
        .exile_all(&[item.object])
        .into_iter()
        .filter(|&card| !g.obj(card).token && g.obj(card).zone.is(ZoneKind::Exile))
        .map(|card| (card, item.controller))
        .collect();
    g.put_all_onto_battlefield(&returning)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its pairing, made when either creature enters.
    abilities: &soulbond::SOULBOND,
    // The ability each creature of the pair has (CR 113.6, 602.2): a mana-only activated ability that exiles the creature
    // that has it and returns it under the activating player's control (CR 400.7, 110.2a).
    delayed: &[ability(
        cost("{1}{U}"),
        exile_then_return_under_your_control,
        "{1}{U}: Exile this creature, then return it to the battlefield under your control.",
    )],
    // "As long as Deadeye Navigator is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them;
    // CR 613.1f, layer 6). The Navigator is one of those creatures, so it has the ability too.
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Deadeye Navigator is paired with another creature, each of those creatures has \"{1}{U}: Exile this creature, then return it to the battlefield under your control.\"",
    )],
    ..oracle::DEADEYE_NAVIGATOR
};
