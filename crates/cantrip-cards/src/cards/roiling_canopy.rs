use cantrip_api::*;
use cantrip_mechanics::{lands, mana, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +3/+3 until end of turn." The intervening "if" is checked again as the ability
/// resolves (CR 603.4): five Forests other than the one that entered, which may have left. A target no longer legal
/// means the ability does nothing (CR 608.2b).
fn pump_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !lands::five_others_of_that_land_type::<{ lands::sub(Subtype::Forest) }>(g, item) {
        return Ok(());
    }
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, creature, 3, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, lands::land_type_you_control_enters_with_five_others::<{ lands::sub(Subtype::Forest) }>),
            pump_creature,
            "Whenever a Forest you control enters, if you control at least five other Forests, target creature you control gets +3/+3 until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::ROILING_CANOPY
};
