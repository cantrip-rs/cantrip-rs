use cantrip_api::*;
use cantrip_mechanics::{affinity, artifacts_you_control, effects, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Creature and planeswalker spells you cast have affinity for artifacts" (CR 702.41a, 702.41b, 604.1): asked as each spell is
/// cast, of its controller's creature and planeswalker spells alone. Tezzeret is not on the battlefield as he is cast himself, so
/// his own spell has none (the 2021 ruling).
fn creature_and_planeswalker_spells_have_affinity(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let chars = q.chars(spell);
    if player != q.controller(source) || !(chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)) {
        return CostDelta::NONE;
    }
    affinity::for_artifacts(q, source, player, costed, &[])
}

/// "Tezzeret deals X damage to each opponent, where X is the number of artifacts you control. You gain X life." X is counted once.
fn drain_for_your_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = artifacts_you_control(g, item.controller) as u32;
    effects::damage_each_opponent_and_gain_life(g, item, x)
}

/// "Exile the top ten cards of your library. Put all artifact cards from among them onto the battlefield." (CR 701.13a): together,
/// under your control; those that did not reach exile are not among them.
fn exile_ten_and_put_the_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 10);
    let exiled = g.exile_all(&top);
    let artifacts: Vec<(ObjectId, PlayerId)> = exiled
        .into_iter()
        .filter(|&card| g.obj(card).zone.is(ZoneKind::Exile) && g.chars(card).is(CardType::Artifact))
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&artifacts)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[creature_and_planeswalker_spells_have_affinity],
    abilities: &[
        ability(
            loyalty(2),
            drain_for_your_artifacts,
            "+2: Tezzeret deals X damage to each opponent, where X is the number of artifacts you control. You gain X life.",
        ),
        ability(loyalty(-3), effects::return_each_target_to_hand, "\u{2212}3: Return target artifact card from your graveyard to your hand.")
            .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD]),
        ability(
            loyalty(-8),
            exile_ten_and_put_the_artifacts,
            "\u{2212}8: Exile the top ten cards of your library. Put all artifact cards from among them onto the battlefield.",
        ),
    ],
    ..oracle::TEZZERET_MASTER_OF_THE_BRIDGE
};
