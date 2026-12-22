use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature you control gains deathtouch and lifelink until end of turn." (CR 702.2, 702.15,
/// 611.2a): both keywords from one layer 6 effect on the target, as Toxin Analysis gives them.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{1}{B}"),
            "Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            triggers::THIS_ENTERS,
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch, Keyword::Lifelink]).0 }>,
            "When this creature enters, target creature you control gains deathtouch and lifelink until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::NEZUMI_PROWLER
};
