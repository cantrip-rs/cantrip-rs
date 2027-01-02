use cantrip_api::*;
use cantrip_mechanics::{domain, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}").and(TAP), |g, item| effects::draw(g, item, 1), "Domain \u{2014} {5}, {T}: Draw a card. This ability costs {1} less to activate for each basic land type among lands you control.")
        .cost_change(domain::ability_costs_less_per_basic_land_type)],
    ..oracle::JODAHS_CODEX
};
