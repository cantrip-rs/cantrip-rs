use cantrip_api::*;
use cantrip_mechanics::{crew, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::you_get_energy::<2>, "{T}: You get {E}{E} (two energy counters)."),
        ability(TAP.and(Cost::pay_energy(2)), effects::tap_targets, "{T}, Pay {E}{E}: Tap target creature.")
            .targets(&[targets::CREATURE]),
        ability(TAP.and(Cost::pay_energy(3)), effects::draw_a_card, "{T}, Pay {E}{E}{E}: Draw a card."),
        ability(
            Cost::pay_energy(4),
            crew::becomes_a_creature,
            "Pay {E}{E}{E}{E}: This Vehicle becomes an artifact creature until end of turn.",
        ),
        crew::crew(4, "Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::BESPOKE_BATTLEWAGON
};
