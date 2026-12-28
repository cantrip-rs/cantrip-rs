use cantrip_api::*;
use cantrip_mechanics::{effects, modified, targets, tokens};
use cantrip_oracle as oracle;

/// "Activate only if you control an attacking modified creature" (CR 602.5, 700.9): asked as the ability is activated.
fn you_control_an_attacking_modified_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller)
        .into_iter()
        .any(|id| targets::attacking_creature_filter(q, asker, Target::Object(id)) && modified::is_modified(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{R}"),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
            "{R}: Creatures you control gain haste until end of turn.",
        ),
        ability(
            cost("{3}{R}{R}"),
            tokens::create_a_dragon_spirit,
            "{3}{R}{R}: Create a 5/5 red Dragon Spirit creature token with flying. Activate only if you control an attacking modified creature.",
        )
        .condition(you_control_an_attacking_modified_creature),
    ],
    ..oracle::GORO_GORO_DISCIPLE_OF_RYUSEI
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_SPIRIT];
