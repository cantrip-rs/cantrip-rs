use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Attacking creatures get -1/-1 until end of turn." (CR 611.2c): the creatures attacking as this resolves, which a creature
/// that attacks later is not.
fn attacking_creatures_get_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::attacking_creatures_get(g, item.object, -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{1}{U}: Target creature an opponent controls attacks this turn if able." (CR 508.1d, 611.2c)
        ability(
            cost("{1}{U}"),
            combat::target_creature_attacks_this_turn_if_able,
            "{1}{U}: Target creature an opponent controls attacks this turn if able.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        // "{1}{B}, {T}: Attacking creatures get -1/-1 until end of turn."
        ability(
            cost("{1}{B}").and(TAP),
            attacking_creatures_get_minus_one,
            "{1}{B}, {T}: Attacking creatures get -1/-1 until end of turn.",
        ),
    ],
    lasting_rules: &[LastingRule { text: "Target creature an opponent controls attacks this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    ..oracle::SHIPWRECK_SINGER
};
