use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures your opponents control have base power and toughness 0/1 until end of turn." (CR 613.4b, 611.2c): the creatures
/// they control as it resolves (the ruling); counters, pumps and switches still apply on top. One instruction (CR 608.2c).
fn flatten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::SetPt(0, 1), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], flatten), ..oracle::FLATLINE };
