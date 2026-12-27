use cantrip_api::*;
use cantrip_mechanics::{commander, greatest_power, tokens};
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature they control with the greatest power." (CR 701.21a, 208.1, 101.4): each opponent
/// chooses among their own tied for the greatest, and all are sacrificed at once.
fn opponents_sacrifice_their_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &opponents)?;
    Ok(())
}

/// "Exile all opponents' graveyards, then create X 0/1 black Thrull creature tokens, where X is the greatest power among
/// creature cards exiled this way." (CR 406.2, 608.2h): each creature card's power is read in the graveyard, as the ruling
/// has it, and counts only if the card reached exile. X is none below 0 (CR 107.1b).
fn exile_graveyards_then_thrulls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.state().opponents(item.controller).collect::<Vec<_>>().into_iter()
        .flat_map(|p| g.state().graveyard_cards(p).collect::<Vec<_>>())
        .collect();
    let powers: Vec<(ObjectId, i32)> = cards
        .iter()
        .map(|&card| (card, g.chars(card)))
        .filter(|(_, c)| c.is(CardType::Creature))
        .map(|(card, c)| (card, i32::from(c.power.unwrap_or_default())))
        .collect();
    let exiled = g.exile_all(&cards);
    let greatest = powers
        .iter()
        .filter(|&&(card, _)| g.obj(card).became.is_some_and(|b| exiled.contains(&b) && g.obj(b).zone.is(ZoneKind::Exile)))
        .map(|&(_, power)| power)
        .max()
        .unwrap_or(0);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::THRULL, greatest.max(0) as u32)?;
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 601.2b, 700.2): one
/// mode, or both while the condition holds as the modes are chosen. Both run in printed order (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(opponents_sacrifice_their_greatest, "Each opponent sacrifices a creature they control with the greatest power."),
    mode(
        exile_graveyards_then_thrulls,
        "Exile all opponents' graveyards, then create X 0/1 black Thrull creature tokens, where X is the greatest power among creature cards exiled this way.",
    ),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SZATS_WILL };

pub static EXTRA: &[&CardDef] = &[&tokens::THRULL];
