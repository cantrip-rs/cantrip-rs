use cantrip_api::*;
use cantrip_mechanics::{effects, spore, targets, tokens};
use cantrip_oracle as oracle;

/// "Sacrifice a Saproling" (CR 701.21a, 612.2): the creature type is a word of this card's text.
fn saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        spore::UPKEEP,
        spore::SAPROLING,
        ability(
            sacrifice(1, saproling),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
            "Sacrifice a Saproling: Target creature gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::VITASPORE_THALLID
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
