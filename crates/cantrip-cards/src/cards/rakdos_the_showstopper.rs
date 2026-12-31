use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature whose coin comes up tails." (CR
/// 705.2, 701.8a, 608.2c): the creatures as this resolves, in battlefield order, their coins flipped at once, then all those
/// with tails destroyed together (the ruling). Nothing can happen between (the ruling).
fn showstopper(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let spared = [words.subtype(Subtype::Demon), words.subtype(Subtype::Devil), words.subtype(Subtype::Imp)];
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && !spared.iter().any(|&s| chars.has_subtype(s))
        })
        .collect();
    let heads = g.flip_coins_for_heads(item.controller, creatures.len() as u32);
    g.end_sentence();
    let doomed: Vec<ObjectId> = creatures.into_iter().zip(heads).filter(|&(_, heads)| !heads).map(|(id, _)| id).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// Flying and trample are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        showstopper,
        "When Rakdos enters, flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature whose coin comes up tails.",
    )],
    ..oracle::RAKDOS_THE_SHOWSTOPPER
};
