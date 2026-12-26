use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// −10: "Tap all creatures your opponents control. You take an extra turn after this one." (CR 701.26a, 500.7): two instructions, the
/// creatures tapped together.
fn tap_and_take_an_extra_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_each_creature_opponents_control(g, item)?;
    g.end_sentence();
    effects::take_an_extra_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::target_creature_cant_be_blocked_this_turn, "+2: Target creature can't be blocked this turn.")
            .targets(&[targets::CREATURE]),
        ability(loyalty(-3), |g, item| effects::draw(g, item, 2), "\u{2212}3: Draw two cards."),
        ability(
            loyalty(-10),
            tap_and_take_an_extra_turn,
            "\u{2212}10: Tap all creatures your opponents control. You take an extra turn after this one.",
        ),
    ],
    ..oracle::MU_YANLING
};
