use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact creature or black creature" (CR 115.1, 105.2): a creature that is an artifact or is black, read through the
/// words of Purge's text (CR 612.2).
fn artifact_creature_or_black_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if {
            let c = q.chars(id);
            c.is(CardType::Artifact) || c.colors.has(q.words(asker.source).color(Color::Black))
        })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_creature_or_black_creature)], effects::destroy_first_target_no_regen),
    ..oracle::PURGE
};
