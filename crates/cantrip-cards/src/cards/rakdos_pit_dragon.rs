use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "{R}{R}: This creature gains flying until end of turn." and "{R}: This creature gets +1/+0 until end of turn."
/// "Hellbent — This creature has double strike as long as you have no cards in hand." (CR 702.4, 613.1f).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}{R}"), effects::this_gains_flying, "{R}{R}: This creature gains flying until end of turn."),
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_no_cards_in_hand,
        statics::have_double_strike,
        "Hellbent \u{2014} This creature has double strike as long as you have no cards in hand.",
    )],
    ..oracle::RAKDOS_PIT_DRAGON
};
