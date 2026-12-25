use cantrip_api::*;
use cantrip_mechanics::{metalcraft, triggers};
use cantrip_oracle as oracle;

/// "Creatures your opponents control lose all abilities and have base power and toughness 1/1 until end of turn" (CR 613.1f,
/// 613.4b, 611.2c): the creatures the opponents control as it resolves each get a layer 6 and a layer 7b effect at this ability's
/// timestamp; counters and pumps still count on top. The intervening "if" is checked again as it resolves (CR 603.4): with fewer
/// than three artifacts left, the trigger's `condition` stops it before this runs. One instruction (CR 608.2c).
fn opposing_creatures_lose_all_abilities_and_become_1_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::SetPt(1, 1), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        opposing_creatures_lose_all_abilities_and_become_1_1,
        "Metalcraft \u{2014} Whenever this creature attacks, if you control three or more artifacts, creatures your opponents control lose all abilities and have base power and toughness 1/1 until end of turn.",
    )
    .condition(metalcraft)],
    ..oracle::VEDALKEN_HUMILIATOR
};
