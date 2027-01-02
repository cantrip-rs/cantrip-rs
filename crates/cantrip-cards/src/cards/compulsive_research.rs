use cantrip_api::*;
use cantrip_mechanics::{discard_two_unless_discarding, targets};
use cantrip_oracle as oracle;

/// "Target player draws three cards. Then that player discards two cards unless they discard a land card." (CR 608.2c, 608.2d,
/// 118.12a)
fn research(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(player, 3);
    g.end_sentence();
    discard_two_unless_discarding(g, item, &[player], |chars| chars.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], research),
    labels: &["Discard a land card", "Discard two cards"],
    ..oracle::COMPULSIVE_RESEARCH
};
