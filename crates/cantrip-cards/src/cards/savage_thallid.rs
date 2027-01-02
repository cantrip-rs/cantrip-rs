use cantrip_api::*;
use cantrip_mechanics::{regenerate, spore, targets, tokens};
use cantrip_oracle as oracle;

/// "Sacrifice a Saproling" (CR 701.21a), the type read through the words of the text (CR 612.2).
fn is_saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

/// "Target Fungus" (CR 115.1, 612.2).
fn fungus(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Fungus])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        spore::UPKEEP,
        spore::SAPROLING,
        ability(sacrifice(1, is_saproling), regenerate::target_effect, "Sacrifice a Saproling: Regenerate target Fungus.")
            .targets(&[target(fungus)]),
    ],
    ..oracle::SAVAGE_THALLID
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
