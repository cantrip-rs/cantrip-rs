use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get_and_gain::<0, 5, { Keywords::of(&[Keyword::Reach]).0 }>),
    ..oracle::TOWER_DEFENSE
};
