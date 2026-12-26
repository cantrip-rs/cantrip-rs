use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This artifact enters with three charge counters on it" (CR 614.1c).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 3>),
    abilities: &[
        // "{G}{G}, {T}: Put a charge counter on this artifact."
        ability(
            cost("{G}{G}, {T}"),
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "{G}{G}, {T}: Put a charge counter on this artifact.",
        ),
        ability(
            cost("{2}, {T}").and(remove_counters(CounterKind::Charge, 1)),
            tokens::create_phyrexian_insects::<1>,
            "{2}, {T}, Remove a charge counter from this artifact: Create a 1/1 green Phyrexian Insect creature token with infect.",
        ),
    ],
    ..oracle::TRIGON_OF_INFESTATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_INSECT];
