use cantrip_api::*;
use cantrip_mechanics::{effects, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), effects::this_gets::<1, -1>, "{R}: This creature gets +1/-1 until end of turn."),
        unearth::ability(mana("{2}{B}"), "Unearth {2}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::UNDEAD_LEOTAU
};
