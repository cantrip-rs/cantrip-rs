use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, history, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, target opponent discards a card for each Zubera that died this turn." (CR 603.10a, 700.4, 701.9b): every
/// Zubera, this one included, whoever controlled it (`history::died_this_turn_with_subtype`), counted as the trigger resolves. The word
/// is read through this card's text (CR 612.2).
fn target_opponent_discards_for_each_zubera(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let zubera = g.words(item.object).subtype(Subtype::Zubera);
    let zuberas = history::died_this_turn_with_subtype(g, zubera);
    discard_chosen(g, opponent, item.object, zuberas)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        target_opponent_discards_for_each_zubera,
        "When this creature dies, target opponent discards a card for each Zubera that died this turn.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ASHEN_SKIN_ZUBERA
};
