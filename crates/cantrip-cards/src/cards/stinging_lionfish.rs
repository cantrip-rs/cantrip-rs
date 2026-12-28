use cantrip_api::*;
use cantrip_mechanics::triggers::FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        choose::may_tap_or_untap_its_target,
        "Whenever you cast your first spell during each opponent's turn, you may tap or untap target nonland permanent.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::STINGING_LIONFISH
};
