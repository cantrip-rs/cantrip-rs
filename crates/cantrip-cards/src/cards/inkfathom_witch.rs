use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

/// "Each unblocked creature has base power and toughness 4/1 until end of turn" (CR 611.2c, 608.2c, 613.4b): the creatures that are
/// unblocked as this resolves, of either player (CR 509.1h), all at once. A creature blocked later, or one that
/// enters afterwards, is not among them; the base power and toughness is layer 7b, so counters and pumps still count on top.
fn each_unblocked_creature_is_4_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(&*g).into_iter().filter(|&id| combat::is_unblocked(&*g, id)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::SetPt(4, 1), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}{B}"), each_unblocked_creature_is_4_1, "{2}{U}{B}: Each unblocked creature has base power and toughness 4/1 until end of turn.")],
    ..oracle::INKFATHOM_WITCH
};
