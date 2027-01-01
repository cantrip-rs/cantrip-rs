use cantrip_api::*;
use cantrip_mechanics::{choose, commander, flashback, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent puts a creature card of their choice from their graveyard onto the battlefield under your control" (CR 608.2d, 110.2a):
/// that player chooses, the card is not a target, and with a creature card there one must be chosen.
fn reanimate_their_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(opponent).collect();
    let creatures: Vec<ObjectId> = graveyard.iter().copied().filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    if creatures.is_empty() {
        return Ok(());
    }
    let rule = select::Selection::listed(select::exactly(1), &graveyard, creatures).called("creature card");
    if let Some(&card) = choose::select_entering(g, opponent, item.object, graveyard, rule, |_, _| item.controller)?.first() {
        g.put_onto_battlefield_by(card, item.controller, false, opponent)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], reanimate_their_choice),
    ways: &[flashback::way(cost("{8}{B}{B}"), "Flashback {8}{B}{B}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)").cost_change(commander::less_by_your_greatest_commander)],
    ..oracle::VISIONS_OF_DREAD
};
