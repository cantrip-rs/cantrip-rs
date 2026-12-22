use cantrip_api::*;
use cantrip_mechanics::{damage_target, lands, lands_you_control, targets};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle." (CR 701.23a)
fn road(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static ROAD: CardDef = CardDef { spell: spell(&[], road), ..oracle::ROAD };

/// "Ruin deals damage to target creature equal to the number of lands you control." (CR 120.3): counted as it resolves.
fn ruin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as u32;
    damage_target(g, item, 0, lands);
    Ok(())
}

pub static RUIN: CardDef = CardDef { spell: spell(&[targets::CREATURE], ruin), ..oracle::RUIN };

pub static CARD: CardDef = CardDef { split: Some((&ROAD, &RUIN)), ..oracle::ROAD_RUIN };
pub static EXTRA: &[&CardDef] = &[&ROAD, &RUIN];
