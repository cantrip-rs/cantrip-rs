use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn creature_with_shadow(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if targets::has_shadow_creature(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{B}").and(TAP), effects::destroy_first_target, "{1}{B}, {T}: Destroy target creature with shadow.")
        .targets(&[target(creature_with_shadow)])],
    ..oracle::DAUTHI_CUTTHROAT
};
