use cantrip_api::*;
use cantrip_mechanics::{counters, cumulative_upkeep, cumulative_upkeep::Payment, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Where X is the number of age counters on it": counted as the damage is divided (CR 601.2d, 603.3d).
fn age_counters_on_this(q: &dyn Query, asker: &Asker, _: u32) -> u32 {
    counters::on_this::<{ CounterKind::Age as usize }>(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::YOUR_END_STEP, effects::damage_divided_among_targets, "At the beginning of your end step, this enchantment deals X damage divided as you choose among any number of target creatures, where X is the number of age counters on it.")
            .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE }])
            .divide(Divide { total: TargetSpec::COUNTED, reads: Some(age_counters_on_this) }),
    ],
    ..oracle::MAGMATIC_CORE
};
