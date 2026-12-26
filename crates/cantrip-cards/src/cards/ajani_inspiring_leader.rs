use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You gain 2 life. Put two +1/+1 counters on up to one target creature." (CR 608.2c): the life comes with no target chosen;
/// with a chosen target that has become illegal the whole ability does nothing (CR 608.2b, the ruling).
fn gain_life_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 2);
    effects::plus_one_counters_on_target::<2>(g, item)
}

/// "Exile target creature. Its controller gains 2 life." (CR 608.2c, 608.2h): the player who controlled it as it left.
fn exile_and_its_controller_gains_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.exile(creature);
    g.gain_life(controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), gain_life_and_grow, "+2: You gain 2 life. Put two +1/+1 counters on up to one target creature.")
            .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-3), exile_and_its_controller_gains_life, "\u{2212}3: Exile target creature. Its controller gains 2 life.")
            .targets(&[targets::CREATURE]),
        ability(
            loyalty(-10),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying, Keyword::DoubleStrike]).0 }>,
            "\u{2212}10: Creatures you control gain flying and double strike until end of turn.",
        ),
    ],
    ..oracle::AJANI_INSPIRING_LEADER
};
