use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "An Eldrazi Scion" (CR 109.2, 205.3m): a permanent with both creature types, token or not, the words read through this
/// creature's text (CR 612.2).
fn eldrazi_scion(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let words = q.words(asker.source);
    q.chars(id).has_subtype(words.subtype(Subtype::Eldrazi)) && q.chars(id).has_subtype(words.subtype(Subtype::Scion))
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_eldrazi_scions::<2>,
            "When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\"",
        ),
        ability(
            sacrifice(1, eldrazi_scion),
            effects::tap_targets,
            "Sacrifice an Eldrazi Scion: Tap target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::DROWNER_OF_HOPE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
