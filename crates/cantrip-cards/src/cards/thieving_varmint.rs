use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP.and(life(1)),
        add_any_color(2).only_for(ManaRestriction::SpellsYouDontOwn),
        "{T}, Pay 1 life: Add two mana of any one color. Spend this mana only to cast spells you don't own.",
    )],
    ..oracle::THIEVING_VARMINT
};
