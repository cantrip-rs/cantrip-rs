use cantrip_api::*;
use cantrip_mechanics::{lands, permanents_with_subtype_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+0 until end of turn, where X is the number of Mountains you control." (CR 608.2h, 611.2a): counted
/// as this resolves, so a Mountain sacrificed to cast it is not among them. The land type is a word of this card (CR 612.2).
fn plus_x_for_your_mountains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mountain = lands::word(g, item.object, lands::sub(Subtype::Mountain));
    let x = permanents_with_subtype_you_control(g, item.controller, mountain) as i32;
    pump(g, item.object, creature, x, 0);
    Ok(())
}

/// "You may sacrifice a Mountain rather than pay this spell's mana cost." (CR 118.9)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], plus_x_for_your_mountains),
    ways: &[way(
        Cost::sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Mountain) }>),
        ZoneKind::Hand,
        "Sacrifice a Mountain",
    )],
    ..oracle::DOWNHILL_CHARGE
};
