use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
            effects::an_additional_beginning_phase,
            "At the beginning of each of your postcombat main phases, there is an additional beginning phase after this phase.",
        ),
    ],
    ..oracle::SPHINX_OF_THE_SECOND_SUN
};
