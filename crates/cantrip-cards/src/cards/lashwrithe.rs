use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[LIVING_WEAPON, equip(mana("{B/P}{B/P}"), "Equip {B/P}{B/P} ({B/P} can be paid with either {B} or 2 life.)")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Swamp) }, false, 1, 1>,
        "Equipped creature gets +1/+1 for each Swamp you control.",
    )],
    ..oracle::LASHWRITHE
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
