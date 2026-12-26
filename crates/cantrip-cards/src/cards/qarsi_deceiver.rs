use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::C).only_for(ManaRestriction::FACE_DOWN_SPELLS_OR_MORPH_COSTS),
        "{T}: Add {C}. Spend this mana only to cast a face-down creature spell, pay a mana cost to turn a manifested creature face up, or pay a morph cost. (A megamorph cost is a morph cost.)",
    )],
    ..oracle::QARSI_DECEIVER
};
