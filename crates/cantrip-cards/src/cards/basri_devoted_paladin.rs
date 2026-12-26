use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks this turn, put a +1/+1 counter on it." (CR 603.7b): any player's creature, each time, until the turn
/// ends, whether or not Basri is still there.
fn attackers_grow_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Vigilance]).0 }>,
            "+1: Put a +1/+1 counter on up to one target creature. It gains vigilance until end of turn.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-1), attackers_grow_this_turn, "\u{2212}1: Whenever a creature attacks this turn, put a +1/+1 counter on it."),
        ability(
            loyalty(-6),
            effects::creatures_you_control_get_and_gain::<2, 2, { Keywords::of(&[Keyword::Flying]).0 }>,
            "\u{2212}6: Creatures you control get +2/+2 and gain flying until end of turn.",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::a_creature_attacks),
        effects::plus_one_counter_on_that_permanent,
        "Whenever a creature attacks this turn, put a +1/+1 counter on it.",
    )],
    ..oracle::BASRI_DEVOTED_PALADIN
};
