use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// "When this creature dies, search your library for up to X basic land cards, where X is this creature's power" (CR 608.2h,
/// 107.3): X is the power it last had on the battlefield, its counters included, and none is found for 0 or less (CR 107.1b).
fn search_up_to_its_last_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0) as u32;
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(x)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[triggered(
        THIS_DIES,
        search_up_to_its_last_power,
        "When this creature dies, search your library for up to X basic land cards, where X is this creature's power, put them onto the battlefield, then shuffle.",
    )],
    ..oracle::RAMPANT_REJUVENATOR
};
