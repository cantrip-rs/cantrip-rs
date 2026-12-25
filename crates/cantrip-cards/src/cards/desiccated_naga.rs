use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{3}{B}: Target opponent loses 2 life and you gain 2 life. Activate only if you control a Liliana planeswalker." (CR 602.5b)
    abilities: &[ability(cost("{3}{B}"), effects::target_player_loses_n_life_you_gain_n::<2>, "{3}{B}: Target opponent loses 2 life and you gain 2 life. Activate only if you control a Liliana planeswalker.")
        .targets(&[targets::OPPONENT])
        .condition(statics::you_control_a::<{ sub(Subtype::Liliana) }>)],
    ..oracle::DESICCATED_NAGA
};
