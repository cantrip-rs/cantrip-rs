use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// Each mode is chosen on its own (CR 700.2). The counter mode takes up to two target creatures; entwined, it comes first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::plus_one_counter_on_each_target, "Put a +1/+1 counter on each of up to two target creatures.")
        .targets(&[targets::CREATURE.between(0, 2)]),
    mode(effects::proliferate, "Proliferate."),
]);

/// "Entwine {3}{W}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{3}{W}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {3}{W} (choose both)"],
    ..oracle::UNBOUNDED_POTENTIAL
};
