use cantrip_api::*;
use cantrip_mechanics::{lands, replacements, statics};
use cantrip_oracle as oracle;

static TO_THE_LIBRARY: Question = Question::new("Library", "put {subject} on top of its owner's library?", "", "Top of library", "Graveyard");

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::have_flying,
            "All Sliver creatures have flying.",
        ),
        static_ability(
            Layer::Ability,
            statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::grant_delayed_ability,
            "All Slivers have \"If this permanent would be put into a graveyard, you may put it on top of its owner's library instead.\"",
        ),
    ],
    delayed: &[given_replacement(
        replacement(
            ReplacementKind::ZoneChange,
            replacements::this_would_be_put_into_a_graveyard,
            replacements::top_of_its_owners_library_instead_apply,
            "puts it on top of its owner's library instead",
        )
        .optional(&TO_THE_LIBRARY),
        "If this permanent would be put into a graveyard, you may put it on top of its owner's library instead.",
    )],
    ..oracle::PULMONIC_SLIVER
};
