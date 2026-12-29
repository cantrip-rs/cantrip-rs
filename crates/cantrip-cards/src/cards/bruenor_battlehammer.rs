use cantrip_api::*;
use cantrip_mechanics::{attach::equipment_count_attached_to, history::activated_an_equip_ability_this_turn, statics};
use cantrip_oracle as oracle;

/// "Each creature you control gets +2/+0 for each Equipment attached to it." (CR 613.4c, layer 7c, 301.5): the Equipment on
/// that creature, whoever controls it.
fn plus_two_power_for_each_equipment_on_it(view: &dyn LayerQuery, _: ObjectId, creature: ObjectId, chars: &mut Chars) {
    let n = equipment_count_attached_to(view, creature) as i32;
    chars.power = chars.power.map(|v| v + 2 * n);
}

/// "You may pay {0} rather than pay the equip cost of the first equip ability you activate each turn." (CR 118.9, 602.2b): on
/// anyone's turn, the first counted over every equip ability they activated this turn, with or without this there.
fn free_first_equip(q: &dyn Query, asker: &Asker, activator: PlayerId, _: ObjectId, def: &ActivatedDef) -> Option<ManaCost> {
    if !def.equip || activator != asker.controller || activated_an_equip_ability_this_turn(q, activator) {
        return None;
    }
    Some(ManaCost::ZERO)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability_for_each(
        Layer::PtModify,
        statics::your_creatures,
        plus_two_power_for_each_equipment_on_it,
        "Each creature you control gets +2/+0 for each Equipment attached to it.",
    )],
    ability_alternatives: &[free_first_equip],
    ..oracle::BRUENOR_BATTLEHAMMER
};
