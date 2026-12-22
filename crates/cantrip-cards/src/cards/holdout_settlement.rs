use cantrip_api::*;
use cantrip_mechanics::TAP_AN_UNTAPPED_CREATURE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}. ({C} represents colorless mana.)"),
        mana_ability(TAP.and(TAP_AN_UNTAPPED_CREATURE), add_any_color(1), "{T}, Tap an untapped creature you control: Add one mana of any color."),
    ],
    ..oracle::HOLDOUT_SETTLEMENT
};
