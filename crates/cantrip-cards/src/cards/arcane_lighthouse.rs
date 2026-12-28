use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Until end of turn, creatures your opponents control lose hexproof and shroud and can't have hexproof or shroud" (CR 113.11,
/// 611.2c, 702.11, 702.18): the creatures the controller's opponents control as it resolves, and no other.
fn opponents_creatures_cant_have_hexproof_or_shroud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let banned = Keywords::of(&[Keyword::Hexproof, Keyword::Shroud]);
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| opponents.contains(&g.controller(id)) && g.chars(id).is(CardType::Creature))
        .collect();
    // One instruction (`Game::one_instruction`): what depends on one creature's hexproof never sees it half-applied.
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::CantHaveKeywords(banned), Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}, {T}"),
            opponents_creatures_cant_have_hexproof_or_shroud,
            "{1}, {T}: Until end of turn, creatures your opponents control lose hexproof and shroud and can't have hexproof or shroud.",
        ),
    ],
    ..oracle::ARCANE_LIGHTHOUSE
};
