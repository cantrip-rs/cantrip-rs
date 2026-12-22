use cantrip_api::*;
use cantrip_mechanics::amass::amass;
use cantrip_mechanics::attach;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever Shagrat attacks, attach up to one target Equipment to it. Then amass Orcs X, where X is the number of Equipment attached
/// to Shagrat." (CR 701.3a, 701.47a): the Equipment is attached first, then every Equipment attached to Shagrat is counted, including
/// any already there; with no Equipment chosen X is that count, and with the chosen Equipment illegal nothing happens. If Shagrat has
/// left the battlefield, nothing is attached and X is the number attached to it as it last was there (CR 608.2h, 113.7a).
fn attach_then_amass_by_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(equipment) = targets::object(g, item, 0) {
        g.attach(equipment, item.object);
    }
    let x = attach::equipment_last_attached_to(g, item.object).len() as i32;
    amass(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, x)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, attach_then_amass_by_equipment, "Whenever Shagrat attacks, attach up to one target Equipment to it. Then amass Orcs X, where X is the number of Equipment attached to Shagrat.")
        .targets(&[up_to_one(targets::EQUIPMENT.filter).labelled("Equipment to attach to Shagrat")])],
    ..oracle::SHAGRAT_LOOT_BEARER
};
