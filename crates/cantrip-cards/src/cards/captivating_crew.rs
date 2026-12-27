use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}"),
        effects::gain_control_untap_haste_until_end_of_turn,
        "{3}{R}: Gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .sorcery_speed()],
    ..oracle::CAPTIVATING_CREW
};
