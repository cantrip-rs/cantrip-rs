use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), effects::untap_targets, "{1}, {T}: Untap target creature.").targets(&[targets::CREATURE])],
    activate_as_though_haste: &[statics::creature_you_control],
    ..oracle::THOUSAND_YEAR_ELIXIR
};
