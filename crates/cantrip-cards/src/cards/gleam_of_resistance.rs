use cantrip_api::*;
use cantrip_mechanics::{effects, typecycling};
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+2 until end of turn. Untap those creatures." The creatures pumped are the ones untapped (CR 608.2c).
fn pump_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::pump_creatures_you_control(g, item, 1, 2);
    g.untap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], pump_and_untap),
    abilities: &[typecycling::basic_landcycling(mana("{1}{W}"), "Basic landcycling {1}{W}")],
    ..oracle::GLEAM_OF_RESISTANCE
};
