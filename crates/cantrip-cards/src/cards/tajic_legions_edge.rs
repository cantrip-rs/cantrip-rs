use cantrip_api::*;
use cantrip_mechanics::{effects, mentor, prevention};
use cantrip_oracle as oracle;

/// Haste is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        ability(cost("{R}{W}"), effects::this_gains_first_strike, "{R}{W}: Tajic gains first strike until end of turn."),
    ],
    preventions: &[prevention::ALL_NONCOMBAT_DAMAGE_TO_YOUR_OTHER_CREATURES],
    ..oracle::TAJIC_LEGIONS_EDGE
};
