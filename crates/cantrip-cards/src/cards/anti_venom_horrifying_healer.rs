use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_IF_IT_WAS_CAST,
        effects::return_first_target_to_battlefield,
        "When Anti-Venom enters, if he was cast, return target creature card from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    preventions: &[PreventionDef {
        hint: "prevents the damage, and puts that many +1/+1 counters on him",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: Some(prevention::put_that_many_plus_one_counters_on_this),
    }],
    ..oracle::ANTI_VENOM_HORRIFYING_HEALER
};
