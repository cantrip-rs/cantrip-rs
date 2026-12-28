use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is the number of Gates you control." (CR 608.2h, 611.2a): X is counted
/// once, as the ability resolves, "Gate" read through this land's words (CR 612.2).
fn pump_by_your_gates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let gate = g.words(item.object).subtype(Subtype::Gate);
    let x = permanents_with_subtype_you_control(g, item.controller, gate) as i32;
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}, {T}"),
            pump_by_your_gates,
            "{2}, {T}: Target creature gets +X/+X until end of turn, where X is the number of Gates you control. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE])
        .sorcery_speed(),
    ],
    ..oracle::BASILISK_GATE
};
