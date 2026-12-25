use cantrip_api::*;
use cantrip_mechanics::{effects, statics::{other_creatures_you_control_with_flying, plus_pt}};
use cantrip_oracle as oracle;

/// "{T}: Other creatures you control with flying get +1/+0 until end of turn" (CR 611.2c): the fliers `item`'s controller
/// controls other than its source as it resolves, and no creature that gains flying or enters later.
fn other_fliers_you_control_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    let you = item.controller;
    effects::pump_creatures_where(g, source, |q, id| id != source && q.controller(id) == you && q.chars(id).has(Keyword::Flying), 1, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_creatures_you_control_with_flying, plus_pt::<0, 1>, "Other creatures you control with flying get +0/+1.")],
    abilities: &[ability(TAP, other_fliers_you_control_get_plus_one, "{T}: Other creatures you control with flying get +1/+0 until end of turn.")],
    ..oracle::SPRITE_NOBLE
};
