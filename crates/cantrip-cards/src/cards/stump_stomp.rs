use cantrip_api::*;
use cantrip_mechanics::{fight, mana, targets};
use cantrip_oracle as oracle;

/// Burnwillow Clearing, the land back face (CR 712.9): "This land enters tapped. {T}: Add {R} or {G}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]), "{T}: Add {R} or {G}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::BURNWILLOW_CLEARING
};

/// "Target creature you control deals damage equal to its power to target creature or planeswalker you don't control" (CR 120.3,
/// 609.7, 608.2b): one-sided, both targets judged as it resolves, so with either illegal then no damage is dealt.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS], fight::first_target_bites_second),
    back: Some(&BACK),
    ..oracle::STUMP_STOMP
};
