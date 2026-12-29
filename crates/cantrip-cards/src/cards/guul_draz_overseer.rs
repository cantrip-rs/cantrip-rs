use cantrip_api::*;
use cantrip_mechanics::effects::pump_other_creatures_you_control;
use cantrip_mechanics::triggers::LANDFALL_ABOUT_THAT_LAND;
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, other creatures you control get +1/+0 until end of turn. If that land is a
/// Swamp, those creatures get +2/+0 until end of turn instead." (CR 611.2c, 603.6a): the land is the one that entered, read
/// through its last known characteristics if it has left (CR 608.2h), the word read through Overseer's own words (CR 612).
/// The creatures are those on the battlefield as the ability resolves (CR 611.2c), not the Overseer itself.
fn landfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let swamp = g.words(item.object).subtype(Subtype::Swamp);
    let on_swamp = matches!(item.subject, Target::Object(land) if g.chars(land).has_subtype(swamp));
    pump_other_creatures_you_control(g, item, if on_swamp { 2 } else { 1 }, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL_ABOUT_THAT_LAND,
        landfall,
        "Landfall \u{2014} Whenever a land you control enters, other creatures you control get +1/+0 until end of turn. If that land is a Swamp, those creatures get +2/+0 until end of turn instead.",
    )],
    ..oracle::GUUL_DRAZ_OVERSEER
};
