use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a Scarecrow" (CR 701.21a, 205.3m): any permanent with the subtype, this one too (it is a Scarecrow), the creature type
/// read through the source's words (CR 612.2). Only a permanent its controller controls can be sacrificed, which the cost sees to.
fn scarecrow(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Scarecrow))
}

/// "Target artifact creature card from your graveyard" (CR 115.1, 205.2): a card in your graveyard that is both a creature and an
/// artifact.
fn artifact_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(sacrifice(1, scarecrow)), |g, item| effects::draw(g, item, 1), "{1}, Sacrifice a Scarecrow: Draw a card."),
        ability(
            cost("{4}, {T}"),
            effects::return_first_target_to_battlefield,
            "{4}, {T}: Return target artifact creature card from your graveyard to the battlefield.",
        )
        .targets(&[target(artifact_creature_card_in_your_graveyard)]),
    ],
    ..oracle::SCARECRONE
};
