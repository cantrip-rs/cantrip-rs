use cantrip_api::*;
use cantrip_mechanics::{domain, effects};
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each basic land type among lands you control" (CR 601.2f by way of 602.2b): the
/// activated ability's own cost change, counted as the ability is activated for the player activating it. Generic mana only.
fn ability_less_per_domain_type(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(domain::count(q, asker.controller) as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}").and(TAP), |g, item| effects::draw(g, item, 1), "Domain \u{2014} {5}, {T}: Draw a card. This ability costs {1} less to activate for each basic land type among lands you control.")
        .cost_change(ability_less_per_domain_type)],
    ..oracle::JODAHS_CODEX
};
