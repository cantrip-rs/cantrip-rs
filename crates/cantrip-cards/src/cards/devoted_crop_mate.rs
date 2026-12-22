use cantrip_api::*;
use cantrip_mechanics::{effects, exert, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::return_first_target_to_battlefield,
        "You may exert this creature as it attacks. When you do, return target creature card with mana value 2 or less from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::DEVOTED_CROP_MATE
};
