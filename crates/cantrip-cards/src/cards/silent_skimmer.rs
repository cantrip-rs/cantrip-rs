use cantrip_api::*;
use cantrip_mechanics::{afflict, devoid, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(THIS_ATTACKS, afflict::defending_player_loses::<2>, "Whenever this creature attacks, defending player loses 2 life.")],
    ..oracle::SILENT_SKIMMER
};
