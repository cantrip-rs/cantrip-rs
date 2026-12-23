use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target artifact or creature card with mana value X from an opponent's graveyard" (CR 115.1, 202.3, 107.3a): X is announced first
/// (CR 601.2b-c), and the card's mana value is exactly that.
fn artifact_or_creature_card_with_mana_value_x_in_an_opponents_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_an_opponents_graveyard(q, asker, t)
        && t.object().is_some_and(|id| {
            let c = q.chars(id);
            (c.is(CardType::Artifact) || c.is(CardType::Creature)) && targets::mana_value_is_x(q, id)
        })
}

/// "Put target ... card ... onto the battlefield tapped under your control. Then that player mills X cards." (CR 110.2a, 701.17a):
/// that player is the opponent whose graveyard the card was in, its owner (CR 400.3). With the target gone nothing happens, the mill
/// neither (CR 608.2b).
fn take_and_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let opponent = g.obj(card).owner;
    g.put_onto_battlefield(card, item.controller, true)?;
    g.mill(opponent, item.x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{B}"),
        take_and_mill,
        "{X}{B}: Put target artifact or creature card with mana value X from an opponent's graveyard onto the battlefield tapped under your control. Then that player mills X cards.",
    )
    .targets(&[target(artifact_or_creature_card_with_mana_value_x_in_an_opponents_graveyard)])
    .targets_after_x()],
    ..oracle::GETH_LORD_OF_THE_VAULT
};
