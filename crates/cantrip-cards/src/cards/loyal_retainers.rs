use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Target legendary creature card in your graveyard" (CR 115.1, 400.3): a creature card you own in your graveyard, legendary.
fn legendary_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

/// "Return target legendary creature card from your graveyard to the battlefield" (CR 400.7, 608.2b): not a copy, and no haste or
/// exile at the end of the turn, unlike Goryo's Vengeance.
fn return_to_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        return_to_the_battlefield,
        "Sacrifice this creature: Return target legendary creature card from your graveyard to the battlefield. Activate only during your turn, before attackers are declared.",
    )
    .targets(&[target(legendary_creature_card_in_your_graveyard)])
    .condition(combat::during_your_turn_before_attackers)],
    ..oracle::LOYAL_RETAINERS
};
