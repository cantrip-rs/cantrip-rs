use cantrip_api::*;
use cantrip_mechanics::{discover, history::card_exiled_as_costs_mana_value, targets::filters};
use cantrip_oracle as oracle;

/// "Discover X, where X is the mana value of the exiled card" (CR 701.57a, 202.3e, 608.2h): the creature card exiled for the cost
/// part after {T}, even if it has since left exile.
fn discover_the_exiled_cards_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = card_exiled_as_costs_mana_value(&*g, item, CostPart(1));
    discover::discover(g, item.controller, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(exile_from_graveyard_of(1, filters::creature)),
        discover_the_exiled_cards_mana_value,
        "{T}, Exile a creature card from your graveyard: Discover X, where X is the mana value of the exiled card. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::ELLIE_AND_ALAN_PALEONTOLOGISTS
};
