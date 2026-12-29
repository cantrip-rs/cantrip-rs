use cantrip_api::*;
use cantrip_mechanics::{domain, pump};
use cantrip_oracle as oracle;

/// "Domain \u{2014} {3}{G}: Until end of turn, this creature gets +1/+1 for each basic land type among lands you control. Activate only once each
/// turn." (CR 611.2a, 305.6, 602.5b): the count is made as the ability resolves, for its controller.
fn this_gets_plus_one_per_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    pump(g, item.object, item.object, n, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}"),
        this_gets_plus_one_per_type,
        "Domain \u{2014} {3}{G}: Until end of turn, this creature gets +1/+1 for each basic land type among lands you control. Activate only once each turn.",
    )
    .once_each_turn()],
    ..oracle::SUNBATHING_ROOTWALLA
};
