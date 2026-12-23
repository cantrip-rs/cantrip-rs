use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{R}, {T}: Attacking creatures gain first strike until end of turn." (CR 611.2c, 702.7)
/// Every creature attacking as the ability resolves, whoever controls it (CR 508.1k), gains first strike until end of turn, and
/// no creature that attacks later does.
fn attacking_creatures_gain_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.is_attacking(id) && g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for id in attackers {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::FirstStrike])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}, {T}"),
        attacking_creatures_gain_first_strike,
        "{R}, {T}: Attacking creatures gain first strike until end of turn.",
    )],
    ..oracle::AKKI_COALFLINGER
};
