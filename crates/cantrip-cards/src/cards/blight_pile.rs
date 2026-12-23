use cantrip_api::*;
use cantrip_mechanics::creatures_with_defender_you_control;
use cantrip_oracle as oracle;

/// "Each opponent loses X life, where X is the number of creatures with defender you control": X is counted as the ability
/// resolves, each permanent read through the layers (CR 613.1d, 613.1f), Blight Pile itself included.
fn each_opponent_loses_defenders_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creatures_with_defender_you_control(g, item.controller) as i32;
    g.each_opponent_loses_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP),
        each_opponent_loses_defenders_you_control,
        "{2}{B}, {T}: Each opponent loses X life, where X is the number of creatures with defender you control.",
    )],
    ..oracle::BLIGHT_PILE
};
