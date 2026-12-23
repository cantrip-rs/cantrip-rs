use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "The top card of your graveyard" (CR 404.1): the last of its cards, a token in it being none (CR 108.2b). A cost's card is chosen among those that pass the filter (CR 118.3), so only the top one is offered.
fn top_card_of_your_graveyard(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.state().graveyard_cards(asker.controller).last() == Some(id)
}

/// "{1}, Exile the top card of your graveyard: Prevent the next 1 damage that would be dealt to target creature this turn." (CR
/// 615.7): a shield of 1 on the target, if it is still a legal target (CR 608.2b).
fn prevent_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(exile_from_graveyard_of(1, top_card_of_your_graveyard)),
        prevent_one,
        "{1}, Exile the top card of your graveyard: Prevent the next 1 damage that would be dealt to target creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent the next 1 damage that would be dealt to target creature this turn.",
    )],
    reads_graveyard_order: true,
    ..oracle::ALMS
};
