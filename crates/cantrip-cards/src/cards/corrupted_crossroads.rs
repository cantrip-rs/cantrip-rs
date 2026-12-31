use cantrip_api::*;
use cantrip_oracle as oracle;

/// "A spell with devoid" (CR 702.114a) has the ability: a spell that is only colorless is not one (the ruling of 2016-01-22).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP.and(life(1)),
            add_any_color(1).only_for(ManaRestriction::DevoidSpells),
            "{T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast a spell with devoid.",
        ),
    ],
    ..oracle::CORRUPTED_CROSSROADS
};
