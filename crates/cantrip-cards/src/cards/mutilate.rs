use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "All creatures get -1/-1 until end of turn for each Swamp you control." (CR 611.2c): the Swamps are counted as the spell resolves.
fn all_creatures_get_minus_one_for_each_swamp(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let swamp = g.words(item.object).subtype(Subtype::Swamp);
    let swamps = permanents_with_subtype_you_control(g, item.controller, swamp) as i32;
    effects::pump_all_creatures(g, item.object, -swamps, -swamps);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], all_creatures_get_minus_one_for_each_swamp),
    ..oracle::MUTILATE
};
