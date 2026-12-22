use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Target nonartifact, nonblack creature" (CR 115.1): a creature that is not an artifact and not black, read through the
/// words of Bone Shredder's text (CR 612).
fn nonartifact_nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if {
            let c = q.chars(id);
            !c.is(CardType::Artifact) && !c.colors.has(q.words(asker.source).color(Color::Black))
        })
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        echo!(cost("{2}{B}"), "Echo {2}{B} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target nonartifact, nonblack creature.")
            .targets(&[target(nonartifact_nonblack_creature)]),
    ],
    ..oracle::BONE_SHREDDER
};
