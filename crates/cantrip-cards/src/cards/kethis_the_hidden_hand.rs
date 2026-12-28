use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Legendary spells you cast cost {1} less to cast." (CR 601.2f, 118.7a): its controller's spells that are legendary as
/// cast, from any zone; only generic mana is taken off.
fn legendary_spells_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.chars(spell).supertypes.legendary { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "Until end of turn, each legendary card in your graveyard gains 'You may play this card from your graveyard.'" (CR 611.2c):
/// the legendary cards there as it resolves, a land to be played as a land drop and any other card cast at the time it may be
/// (CR 601.3, 305.1; the rulings), by an ability the card has (`PlayGrant::gained`). A card that leaves the graveyard is a new object without it (CR 400.7).
fn legendary_cards_may_be_played(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let legends: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| g.chars(card).supertypes.legendary).collect();
    for card in legends {
        g.allow_play(card, you, PlayGrant { gained: true, lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[legendary_spells_cost_one_less],
    abilities: &[ability(exile_from_graveyard_of(2, targets::filters::legendary_card), legendary_cards_may_be_played, "Exile two legendary cards from your graveyard: Until end of turn, each legendary card in your graveyard gains \"You may play this card from your graveyard.\"")],
    ..oracle::KETHIS_THE_HIDDEN_HAND
};
