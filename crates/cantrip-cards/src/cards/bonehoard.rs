use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::graveyards::creature_cards_in_graveyards_in_layers;
use cantrip_oracle as oracle;

/// "+X/+X, where X is the number of creature cards in all graveyards" (CR 613.4c, layer 7c), counted afresh on every pass.
fn plus_x_for_creature_cards_in_all_graveyards(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let x = creature_cards_in_graveyards_in_layers(q).count() as i32;
    chars.power = chars.power.map(|v| v + x);
    chars.toughness = chars.toughness.map(|v| v + x);
}

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_x_for_creature_cards_in_all_graveyards,
        "Equipped creature gets +X/+X, where X is the number of creature cards in all graveyards.",
    )],
    ..oracle::BONEHOARD
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
