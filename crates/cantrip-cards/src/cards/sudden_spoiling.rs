use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Until end of turn, creatures target player controls lose all abilities and have base power and toughness 0/2" (CR 611.2c,
/// 613.1f, 613.4b, 611.2a). The creatures that player controls as this resolves each get the two effects, in one instruction
/// (CR 608.2c), until the end of the turn; a creature that comes under that player's control later is not affected, and an
/// ability it gains later stays (CR 613.7, the rulings). With the target gone, nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let source = item.object;
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(source, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
            g.add_effect(source, creature, EffectKind::SetPt(0, 2), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): while it is on the stack, players can't cast spells or activate abilities that aren't mana
    // abilities; the core enforces it.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::SUDDEN_SPOILING
};
