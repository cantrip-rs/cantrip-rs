use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// −7: "Creatures you control with flying get +5/+5 until end of turn." (CR 611.2c): the creatures you control that have flying as
/// this resolves; one that gains or loses flying later is not looked at again.
fn pump_your_fliers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |g, id| g.controller(id) == you && g.chars(id).keywords.has(Keyword::Flying), 5, 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_creature_gets_until_your_next_turn::<-5, 0>, "+1: Until your next turn, up to one target creature gets -5/-0.")
            .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-3), effects::return_each_target_to_hand, "\u{2212}3: Return up to two target creatures to their owners' hands.")
            .targets(&[targets::CREATURE.between(0, 2)]),
        ability(loyalty(-7), pump_your_fliers, "\u{2212}7: Creatures you control with flying get +5/+5 until end of turn."),
    ],
    ..oracle::MU_YANLING_CELESTIAL_WIND
};
