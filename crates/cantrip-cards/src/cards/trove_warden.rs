use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put each permanent card exiled with it onto the battlefield under the control of that card's owner." (CR 607.2a, 110.2a): all at once.
/// The link outlives this creature (CR 113.7a).
fn put_the_exiled_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId, bool)> = g
        .exiled_with(g.linked(item))
        .into_iter()
        .filter(|&card| targets::is_permanent_card(&g.chars(card)))
        .map(|card| (card, g.obj(card).owner, false))
        .collect();
    g.put_all_onto_battlefield_as(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LANDFALL,
            effects::exile_first_target_with_this,
            "Landfall — Whenever a land you control enters, exile target permanent card with mana value 3 or less from your graveyard.",
        )
        .targets(&[targets::PERMANENT_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD]),
        triggered(
            triggers::THIS_DIES,
            put_the_exiled_cards,
            "When this creature dies, put each permanent card exiled with it onto the battlefield under the control of that card's owner.",
        ),
    ],
    ..oracle::TROVE_WARDEN
};
