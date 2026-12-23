use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, pump, statics};
use cantrip_oracle as oracle;

/// "{4}{R}{G}: Radha gets +X/+X until end of turn, where X is the number of lands you control." X is counted once, as the
/// ability resolves (CR 608.2h).
fn this_gets_plus_x_x_for_the_lands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as i32;
    pump(g, item.object, item.object, lands, lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{R}{G}"),
        this_gets_plus_x_x_for_the_lands_you_control,
        "{4}{R}{G}: Radha gets +X/+X until end of turn, where X is the number of lands you control.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_during_your_turn,
        statics::have_first_strike,
        "During your turn, Radha has first strike.",
    )],
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopLands],
    ..oracle::RADHA_HEART_OF_KELD
};
