use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// Ondu Skyruins, the land face (CR 712.3): "This land enters tapped." (CR 614.1c) and "{T}: Add {W}."
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    ..oracle::ONDU_SKYRUINS
};

pub static CARD: CardDef = CardDef { spell: spell(&[], effects::destroy_all_permanents_not_of_type::<{ CardType::Land as u8 }>), back: Some(&BACK), ..oracle::ONDU_INVERSION };
