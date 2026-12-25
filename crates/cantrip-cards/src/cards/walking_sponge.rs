use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "{T}: Target creature loses your choice of flying, first strike, or trample until end of turn." The controller chooses the
/// keyword as the ability resolves (CR 608.2, 611.2a, 613.1f). The loss is skipped if the target is gone.
fn target_creature_loses_chosen_keyword(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let chosen = choose::option(g, item.controller, item.object, item.ability.card, 0..3)?;
    let keyword = [Keyword::Flying, Keyword::FirstStrike, Keyword::Trample][usize::from(chosen)];
    g.add_effect(item.object, creature, EffectKind::LoseKeywords(Keywords::of(&[keyword])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        target_creature_loses_chosen_keyword,
        "{T}: Target creature loses your choice of flying, first strike, or trample until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    labels: &["Flying", "first strike", "trample"],
    ..oracle::WALKING_SPONGE
};
