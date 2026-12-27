use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}{U}{B}, {T}"), effects::target_player_mills::<3>, "{1}{U}{B}, {T}: Target player mills three cards.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::NEPHALIA_DROWNYARD
};
