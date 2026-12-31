use cantrip_api::*;
use cantrip_mechanics::{attach::equipment_last_attached_to, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, create a 2/2 white Cat creature token for each Equipment attached to Kemba." (CR 111.1):
/// the Equipment is counted as the ability resolves, or, if Kemba has left the battlefield by then, as it last was there (CR 608.2h).
fn create_a_cat_for_each_equipment_attached(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = equipment_last_attached_to(g, item.object).len();
    tokens::create(g, item.controller, &tokens::CAT_2_2, count as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        create_a_cat_for_each_equipment_attached,
        "At the beginning of your upkeep, create a 2/2 white Cat creature token for each Equipment attached to Kemba.",
    )],
    ..oracle::KEMBA_KHA_REGENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_2_2];
