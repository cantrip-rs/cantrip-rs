use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::EchoForNothing],
    abilities: &[ability(cost("{R}"), effects::this_gains_protection_from_color::<{ Color::Red as u8 }>, "{R}: This creature gains protection from red until end of turn.")],
    ..oracle::THICK_SKINNED_GOBLIN
};
