use cantrip_api::*;
use cantrip_mechanics::{choose, library, prevention, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "As long as an artifact creature you control is attacking, prevent all damage that would be dealt to Sanwell." (CR 604.2, 615.1):
/// Sanwell is one while an artifact and attacking. What attacks is a creature, or it is removed from combat (CR 506.4).
fn to_sanwell_while_your_artifact_creature_attacks(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    prevention::damage_to_this(q, asker, d)
        && q.state().battlefield().iter().any(|&id| {
            q.controller(id) == asker.controller && q.chars(id).is(CardType::Artifact) && q.is_attacking(id)
        })
}

/// "Exile the top six cards of your library. You may cast a Vehicle or artifact creature spell from among them. Then put the rest on the
/// bottom of your library in a random order." (CR 608.2g, 401.4): its costs are paid, and it is cast now or not at all (the rulings).
fn cast_from_the_top_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let vehicle = g.words(item.object).subtype(Subtype::Vehicle);
    let top = top_of_library(g, you, 6);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    choose::cast_up_to_among(g, you, item.object, Purpose::Cast, &exiled, 1, CastTerms::default(), |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        spell.has_subtype(vehicle) || spell.is(CardType::Artifact) && spell.is(CardType::Creature)
    })?;
    g.end_sentence();
    library::rest_of_exiled_to_bottom_in_random_order(g, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to Sanwell",
        applies: to_sanwell_while_your_artifact_creature_attacks,
        amount: PreventionAmount::All,
        then: None,
    }],
    abilities: &[triggered(
        triggers::THIS_BECOMES_TAPPED,
        cast_from_the_top_six,
        "Whenever Sanwell becomes tapped, exile the top six cards of your library. You may cast a Vehicle or artifact creature spell from among them. Then put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::SANWELL_AVENGER_ACE
};
