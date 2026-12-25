use cantrip_api::*;
use cantrip_mechanics::{effects, lands, mana, targets, triggers};
use cantrip_oracle as oracle;

/// "{2}{R}{G}: This land becomes a 3/4 red and green Dinosaur creature until end of turn. It's still a land." (CR 611.2a).
fn land_becomes_3_4_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0);
    lands::becomes_creature_until_end_of_turn(g, item, (3, 4), colors, Subtype::Dinosaur, Keywords::NONE);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]), "{T}: Add {R} or {G}."),
        ability(
            cost("{2}{R}{G}"),
            land_becomes_3_4_red,
            "{2}{R}{G}: This land becomes a 3/4 red and green Dinosaur creature until end of turn. It's still a land.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            effects::another_attacking_creature_gets_and_untaps::<2, 0>,
            "Whenever this land attacks, another target attacking creature gets +2/+0 until end of turn. Untap that creature.",
        )
        .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::RESTLESS_RIDGELINE
};
