use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Creatures your opponents control lose hexproof and indestructible until end of turn" (CR 611.2a, 702.11, 702.12): the creatures
/// among the permanents of the ability's controller's opponents, read as it resolves, so a creature that comes under their control
/// afterwards is not one of them. Only creatures lose them, where The Fire Nation Drill's ability takes every permanent.
fn creatures_your_opponents_control_lose_hexproof_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lost = Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible]);
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| opponents.contains(&g.controller(id)) && g.chars(id).is(CardType::Creature))
        .collect();
    // One instruction (`Game::one_instruction`): "creatures ... lose hexproof and indestructible" is one "each", never judged half-applied.
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::LoseKeywords(lost), Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this enchantment enters, draw a card."),
        ability(
            cost("{G}"),
            creatures_your_opponents_control_lose_hexproof_and_indestructible,
            "{G}: Creatures your opponents control lose hexproof and indestructible until end of turn.",
        ),
    ],
    ..oracle::BONDS_OF_MORTALITY
};
