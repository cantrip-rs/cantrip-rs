use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{W}{B}").and(TAP), effects::destroy_first_target, "{1}{W}{B}, {T}: Destroy target creature or enchantment.")
            .targets(&[target(targets::creature_or_enchantment)]),
        ability(cost("{2}{U}"), effects::untap_self, "{2}{U}: Untap this creature."),
    ],
    ..oracle::ETHERSWORN_ADJUDICATOR
};
