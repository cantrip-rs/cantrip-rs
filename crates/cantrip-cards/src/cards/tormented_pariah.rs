use cantrip_api::*;
use cantrip_mechanics::werewolves;
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef { abilities: &[werewolves::TRANSFORM_AFTER_TWO_SPELLS], ..oracle::RAMPAGING_WEREWOLF };

pub static CARD: CardDef =
    CardDef { abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS], back: Some(&BACK), ..oracle::TORMENTED_PARIAH };
