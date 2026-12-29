use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_any_color(1).only_for(ManaRestriction::MulticoloredSpells),
        "{T}: Add one mana of any color. Spend this mana only to cast a multicolored spell.",
    )],
    ..oracle::PILLAR_OF_THE_PARUNS
};
