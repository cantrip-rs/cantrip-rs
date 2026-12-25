use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{U}").and(TAP),
            effects::target_doesnt_untap_during_its_controllers_next_untap_step,
            "{1}{U}, {T}: Target creature doesn't untap during its controller's next untap step.",
        )
        .targets(&[targets::CREATURE]),
        ability(cost("{2}{B}").and(TAP), |g, item| effects::surveil(g, item, 2), "{2}{B}, {T}: Surveil 2."),
    ],
    ..oracle::HOUSE_GUILDMAGE
};
