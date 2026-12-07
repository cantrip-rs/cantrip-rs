use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target nonartifact, nonblack creature" (CR 115.1): a creature that is not an artifact and not black, read through the
/// words of Shriekmaw's text (CR 612).
fn nonartifact_nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if {
            let c = q.chars(id);
            !c.is(CardType::Artifact) && !c.colors.has(q.words(asker.source).color(Color::Black))
        })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target nonartifact, nonblack creature.")
            .targets(&[target(nonartifact_nonblack_creature)]),
        evoke::sacrifice_trigger("When Shriekmaw enters, if its evoke cost was paid, its controller sacrifices it."),
    ],
    ways: &[evoke::way(Cost::mana(mana("{1}{B}")), "Evoke {1}{B}")],
    ..oracle::SHRIEKMAW
};
