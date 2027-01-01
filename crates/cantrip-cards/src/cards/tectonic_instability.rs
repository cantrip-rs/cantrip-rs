use cantrip_api::*;
use cantrip_mechanics::triggers::a_land_enters;
use cantrip_oracle as oracle;

/// "Whenever a land enters, tap all lands its controller controls." (CR 603.6a, 701.26a, 608.2h): the lands of the player who
/// controls the entering land as the ability resolves, or controlled it as it last existed, tapped together, the new land
/// among them.
fn tap_that_players_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = item.subject.object() else { return Ok(()) };
    let player = g.controller(land);
    let lands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.tap_together(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_land_enters),
        tap_that_players_lands,
        "Whenever a land enters, tap all lands its controller controls.",
    )],
    ..oracle::TECTONIC_INSTABILITY
};
