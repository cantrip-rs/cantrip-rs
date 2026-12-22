use cantrip_api::*;
use cantrip_mechanics::snow;
use cantrip_oracle as oracle;

/// "{3}{G}: This creature gets +X/+X until end of turn, where X is the number of snow permanents you control" (CR 613.4c, 205.4g,
/// 608.2h): X is counted once, as the ability resolves, from its controller's snow permanents on the battlefield, and does not
/// change later in the turn. Trample is a core keyword.
fn gets_plus_x_snow_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = snow::permanents_you_control(g, item.controller);
    cantrip_mechanics::pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}"), gets_plus_x_snow_permanents, "{3}{G}: This creature gets +X/+X until end of turn, where X is the number of snow permanents you control.")],
    ..oracle::CONIFER_WURM
};
