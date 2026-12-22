use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;
use super::undercity::CARD as UNDERCITY;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::take_the_initiative, "When this creature enters, you take the initiative."),
        ability(
            cost("{T}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace, Keyword::Haste]).0 }>,
            "Mantle of Inspiration \u{2014} {T}: Target creature gains menace and haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::STIRRING_BARD
};

/// The Undercity is the dungeon the initiative ventures into; listing it here puts it in the card table of a build made of
/// few cards (see `shared_definitions` in tools/maintenance/card-mutate.py).
pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
