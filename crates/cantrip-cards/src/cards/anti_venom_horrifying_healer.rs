use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "If damage would be dealt to Anti-Venom" (CR 615.1): damage of any source, combat or not, dealt to it.
fn dealt_to_it(_: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.target == Target::Object(asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_IF_IT_WAS_CAST,
        effects::return_first_target_to_battlefield,
        "When Anti-Venom enters, if he was cast, return target creature card from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    preventions: &[PreventionDef {
        hint: "prevents the damage, and puts that many +1/+1 counters on him",
        applies: dealt_to_it,
        amount: PreventionAmount::All,
        then: Some(prevention::put_that_many_plus_one_counters_on_this),
    }],
    ..oracle::ANTI_VENOM_HORRIFYING_HEALER
};
