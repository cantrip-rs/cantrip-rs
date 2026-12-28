use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of the end step, if you control no artifacts, sacrifice this land." (CR 513.1, 603.4): every end step, and
/// the intervening "if" is read as it triggers and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, if you control no artifacts, sacrifice this land.")
            .condition(statics::you_control_no_card_type::<{ CardType::Artifact as u8 }, false>),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::GLIMMERVOID
};
