use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, triggers};
use cantrip_oracle as oracle;

/// The death trigger's target is chosen at random as it goes on the stack, among the opponents it could target (CR 603.3d); this
/// creature deals the damage as it last was on the battlefield (CR 113.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            combat::attack_a_random_opponent_this_combat,
            "Frenzied Rampage \u{2014} At the beginning of combat on your turn, choose an opponent at random. This creature attacks that player this combat if able.",
        ),
        triggered(triggers::THIS_DIES, effects::damage_first_target::<4>, "When this creature dies, it deals 4 damage to target opponent chosen at random.")
            .targets(&[targets::OPPONENT.chosen_at_random()]),
    ],
    ..oracle::KNIGHT_RAMPAGER
};
