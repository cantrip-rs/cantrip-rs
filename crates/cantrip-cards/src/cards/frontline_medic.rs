use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target spell with {X} in its mana cost" (CR 107.3, 202.1): asked of the symbols printed in the mana cost, so a spell cast with X
/// chosen as 0 is one, and a spell whose {X} is only in another cost is not.
fn spell_with_x_in_its_mana_cost(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_cost(id).x > 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
            "Whenever this creature and at least two other creatures attack, creatures you control gain indestructible until end of turn.",
        ),
        // The sacrifice is the cost (CR 701.21a), paid whether or not the spell's controller pays {3} (CR 118.12).
        ability(
            SACRIFICE_THIS,
            effects::counter_first_target_unless_pays::<3>,
            "Sacrifice this creature: Counter target spell with {X} in its mana cost unless its controller pays {3}.",
        )
        .targets(&[target(spell_with_x_in_its_mana_cost)]),
    ],
    ..oracle::FRONTLINE_MEDIC
};
