use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Three red activated abilities on the creature itself: "{R}: This creature gets +1/+0 until end of turn." (CR 611.2a), "{R}: ...
/// gains first strike until end of turn." (CR 702.7b) and "{R}: ... gains haste until end of turn." (CR 702.10b). Flying is printed.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
        ability(cost("{R}"), effects::this_gains_first_strike, "{R}: This creature gains first strike until end of turn."),
        ability(cost("{R}"), effects::this_gains_haste, "{R}: This creature gains haste until end of turn."),
    ],
    ..oracle::SKYSHIP_STALKER
};
