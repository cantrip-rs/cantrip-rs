use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Trample, Keyword::Infect]).0 }>),
    ..oracle::TRIUMPH_OF_THE_HORDES
};
