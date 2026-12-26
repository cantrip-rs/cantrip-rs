use cantrip_api::*;
use cantrip_mechanics::{effects, fading};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<3>),
    abilities: &[
        ability(
            remove_counters(CounterKind::Fade, 1),
            effects::this_gets::<1, 1>,
            "Remove a fade counter from this creature: This creature gets +1/+1 until end of turn.",
        ),
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Phyrexian Prowler. If you can't, sacrifice it."),
    ],
    ..oracle::PHYREXIAN_PROWLER
};
