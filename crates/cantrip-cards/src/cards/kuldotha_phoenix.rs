use cantrip_api::*;
use cantrip_mechanics::{effects::return_this_card_to_battlefield, metalcraft, your_upkeep};
use cantrip_oracle as oracle;

/// "Activate only during your upkeep and only if you control three or more artifacts" (CR 602.5b): both halves are read as the ability
/// is activated, from the graveyard the ability is printed to work in.
fn upkeep_with_metalcraft(q: &dyn Query, asker: &Asker) -> bool {
    your_upkeep(q, asker) && metalcraft(q, asker)
}

/// "Metalcraft — {4}: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if you control three
/// or more artifacts." (CR 602.5, 400.7): the same return Ashen Ghoul's graveyard ability uses.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}"),
        return_this_card_to_battlefield,
        "Metalcraft \u{2014} {4}: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if you control three or more artifacts.",
    )
    .condition(upkeep_with_metalcraft)
    .from(ZoneKind::Graveyard)],
    ..oracle::KULDOTHA_PHOENIX
};
