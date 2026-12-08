use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// −X: "Search your library for an artifact card with mana value X or less, put it onto the battlefield, then shuffle."
/// X is announced as the ability is activated, up to Tezzeret's loyalty (CR 606.4, 107.3a); the search of a hidden zone may
/// find nothing (CR 701.23b) and the library is shuffled either way. The card enters under the activator's control.
fn fetch_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::artifact_cards(select::up_to(1)).with(select::mana_value_at_most(item.x));
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

/// −5: "Artifacts you control become artifact creatures with base power and toughness 5/5 until end of turn." The artifacts
/// are the ones the controller has as the ability resolves, and no artifact that arrives later is affected (CR 611.2c). Each
/// becomes an "artifact creature": it gains both types and keeps its others (CR 205.1b, 613.1d), so it stays an artifact if
/// another effect made it one and then ends; and it gets a layer 7b setting effect (CR 613.4b), so counters
/// and pumps count on top; it applies to artifacts that are already creatures, and the artifacts are one instruction.
fn artifacts_become_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    instruction(g, |g| {
        for id in artifacts {
            g.add_effect(item.object, id, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::EndOfTurn);
            g.add_effect(item.object, id, EffectKind::SetPt(5, 5), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::untap_targets, "+1: Untap up to two target artifacts.").targets(&[targets::ARTIFACT.between(0, 2)]),
        ability(loyalty_minus_x(), fetch_artifact, "\u{2212}X: Search your library for an artifact card with mana value X or less, put it onto the battlefield, then shuffle."),
        ability(loyalty(-5), artifacts_become_creatures, "\u{2212}5: Artifacts you control become artifact creatures with base power and toughness 5/5 until end of turn."),
    ],
    ..oracle::TEZZERET_THE_SEEKER
};
