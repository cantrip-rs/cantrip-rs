use cantrip_api::*;
use cantrip_mechanics::{effects, exchange, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::scry_one, "At the beginning of your upkeep, scry 1."),
        ability(cost("{5}{U}"), exchange::control_of_this_and_target, "{5}{U}: Exchange control of this enchantment and target nonland permanent. Activate only as a sorcery.")
            .targets(&[targets::NONLAND_PERMANENT])
            .sorcery_speed(),
    ],
    ..oracle::EYES_EVERYWHERE
};
