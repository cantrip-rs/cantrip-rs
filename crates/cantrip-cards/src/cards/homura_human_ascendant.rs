use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// Homura's Essence, the flipped half (CR 710.1b): a legendary enchantment.
pub static FLIPPED: CardDef = CardDef {
    // The creature that has it is the one it pumps ("this creature").
    delayed: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")],
    statics: &[
        static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<2, 2>, "Creatures you control get +2/+2"),
        static_ability(Layer::Ability, statics::your_creatures, statics::have_flying, "and have flying"),
        static_ability(
            Layer::Ability,
            statics::your_creatures,
            statics::grant_delayed_ability,
            "and \"{R}: This creature gets +1/+0 until end of turn.\"",
        ),
    ],
    ..oracle::HOMURAS_ESSENCE
};

pub static CARD: CardDef = CardDef {
    // "Homura can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(triggers::THIS_DIES, effects::return_it_flipped, "When Homura dies, return it to the battlefield flipped.")],
    flip: Some(&FLIPPED),
    ..oracle::HOMURA_HUMAN_ASCENDANT
};
