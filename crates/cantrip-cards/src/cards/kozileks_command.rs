use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player creates X 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."" (CR 111.2).
fn spawns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, player, &tokens::ELDRAZI_SPAWN, item.x)?;
    Ok(())
}

/// "Target player scries X, then draws a card." (CR 701.22, 121.1).
fn scry_x_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    cantrip_mechanics::scry(g, player, item.object, item.x as usize)?;
    g.end_sentence();
    g.draw(player, 1);
    Ok(())
}

/// "Exile up to X target cards from graveyards." (CR 406.2, 608.2b): those still legal, at once.
fn exile_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    g.exile_all(&cards);
    Ok(())
}

/// "Choose two" (CR 700.2, 700.2d): two different modes, carried out in the order printed (CR 608.2c), X announced before the
/// targets (CR 601.2b-c).
static MODAL: ModalDef = modes(&[
    mode(spawns, "Target player creates X 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\"").targets(&[targets::PLAYER]),
    mode(scry_x_then_draw, "Target player scries X, then draws a card.").targets(&[targets::PLAYER]),
    mode(effects::exile_first_target, "Exile target creature with mana value X or less.").targets(&[targets::CREATURE_WITH_MANA_VALUE_X_OR_LESS]),
    mode(exile_cards, "Exile up to X target cards from graveyards.").targets(&[targets::CARD_IN_A_GRAVEYARD.between(0, TargetSpec::COUNTED)]),
])
.choose(2, 2);

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), late_targets: true, ..oracle::KOZILEKS_COMMAND };
