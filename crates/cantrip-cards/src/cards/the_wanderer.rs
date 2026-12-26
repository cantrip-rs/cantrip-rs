use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Prevent all noncombat damage that would be dealt to you and other permanents you control" (CR 615.1, 604.1): damage dealt to The
/// Wanderer herself is not prevented.
fn noncombat_to_you_or_your_other_permanents(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    !d.combat
        && match d.target {
            Target::Player(player) => player == asker.controller,
            Target::Object(id) => id != asker.source && q.is_on_battlefield(id) && q.controller(id) == asker.controller,
            _ => false,
        }
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all noncombat damage that would be dealt to you and other permanents you control",
        applies: noncombat_to_you_or_your_other_permanents,
        amount: PreventionAmount::All,
        then: None,
    }],
    abilities: &[ability(loyalty(-2), effects::exile_first_target, "\u{2212}2: Exile target creature with power 4 or greater.")
        .targets(&[targets::CREATURE_WITH_POWER_4_OR_GREATER])],
    ..oracle::THE_WANDERER
};
