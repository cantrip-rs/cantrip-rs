use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Refraction Elemental: "Ward\u{2014}Pay 2 life." and "Whenever you cast a spell, this creature deals 2 damage to each opponent."
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggers::ward_life::<2>("Ward\u{2014}Pay 2 life. (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays 2 life.)"),
        triggered(
            triggers::YOU_CAST_A_SPELL,
            effects::damage_each_opponent_n::<2>,
            "Whenever you cast a spell, this creature deals 2 damage to each opponent.",
        ),
    ],
    ..oracle::REFRACTION_ELEMENTAL
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| {
            effects::damage_each_creature_and_planeswalker(g, item, 3);
            Ok(())
        },
        "When this Siege enters, it deals 3 damage to each creature and each planeswalker.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_KARSUS
};
