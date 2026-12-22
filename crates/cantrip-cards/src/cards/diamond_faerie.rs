use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Snow creatures you control get +1/+1 until end of turn." The snow creatures its controller controls as it resolves (CR 611.2c,
/// 205.4g), pumped as one instruction; a creature that enters later does not get it, and the Faerie counts itself (it is a snow
/// creature).
fn snow_creatures_get(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |g, id| g.chars(id).supertypes.snow && g.controller(id) == you, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{S}"), snow_creatures_get,
        "{1}{S}: Snow creatures you control get +1/+1 until end of turn. ({S} can be paid with one mana from a snow source.)")],
    ..oracle::DIAMOND_FAERIE
};
