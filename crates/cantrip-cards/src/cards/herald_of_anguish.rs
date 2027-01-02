use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Improvise and flying are keywords from the content JSON. "At the beginning of your end step, each opponent discards a card"
/// (CR 603.2, 701.9a). "{1}{B}, Sacrifice an artifact: Target creature gets -2/-2 until end of turn" pays the mana and sacrifices
/// any artifact you control as the cost (CR 118.3, 701.21a); the target is chosen as the ability goes on the stack (CR 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            effects::each_opponent_discards_a_card,
            "At the beginning of your end step, each opponent discards a card.",
        ),
        ability(
            cost("{1}{B}").and(sacrifice(1, targets::filters::artifact)),
            effects::target_creature_gets::<-2, -2>,
            "{1}{B}, Sacrifice an artifact: Target creature gets -2/-2 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::HERALD_OF_ANGUISH
};
