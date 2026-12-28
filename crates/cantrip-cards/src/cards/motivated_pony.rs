use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// "Attacking creatures get +1/+1 until end of turn. If a Food entered the battlefield under your control this turn, untap
/// those creatures and they get an additional +2/+2 until end of turn." (CR 608.2c, 611.2c): "those creatures" are the
/// ones attacking as the first sentence is applied. A Food is any permanent that was one as it entered (CR 603.6a).
fn rally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let those: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).collect();
    instruction(g, |g| {
        for &creature in &those {
            pump(g, item.object, creature, 1, 1);
        }
    });
    g.end_sentence();
    let food = g.words(item.object).subtype(Subtype::Food);
    if g.history().entered().any(|e| e.controller == item.controller && e.chars(&*g).has_subtype(food)) {
        g.untap_together(&those);
        instruction(g, |g| {
            for &creature in &those {
                pump(g, item.object, creature, 2, 2);
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        rally,
        "Whenever this creature attacks, attacking creatures get +1/+1 until end of turn. If a Food entered the battlefield under your control this turn, untap those creatures and they get an additional +2/+2 until end of turn.",
    )],
    ..oracle::MOTIVATED_PONY
};
