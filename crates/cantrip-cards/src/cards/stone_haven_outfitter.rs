use cantrip_api::*;
use cantrip_mechanics::attach;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{equipped_creatures_you_control, plus_pt};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever an equipped creature you control dies" (CR 700.4, 603.10a): the creature is looked back on as it last was on the
/// battlefield, whoever controls the Equipment and whether or not that left with it. One draw however many Equipment it had.
fn equipped_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if attach::was_equipped(q, *old) => Some(fired),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, equipped_creature_you_control_dies),
        effects::draw_a_card,
        "Whenever an equipped creature you control dies, draw a card.",
    )],
    statics: &[static_ability(Layer::PtModify, equipped_creatures_you_control, plus_pt::<1, 1>, "Equipped creatures you control get +1/+1.")],
    ..oracle::STONE_HAVEN_OUTFITTER
};
