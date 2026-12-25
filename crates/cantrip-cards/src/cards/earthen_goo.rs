use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[cumulative_upkeep!(
            Payment::Mana(mana("{R/G}")),
            "Cumulative upkeep {R} or {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_pt_per_counter_on_this::<{ CounterKind::Age as usize }, 1, 1>,
        "This creature gets +1/+1 for each age counter on it.",
    )],
    ..oracle::EARTHEN_GOO
};
