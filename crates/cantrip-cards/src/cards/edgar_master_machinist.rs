use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, history, next_creature_counter, pump, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast an artifact spell from your graveyard" (CR 601.3, 604.1): on your turn only,
/// once per turn, and an artifact card of its own type as it would be cast (`card_of_type`).
fn cast_an_artifact_once_each_turn(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    cast_from_your_graveyard::card_of_type::<{ CardType::Artifact as u8 }>(q, asker, card, player)
}

/// "If you cast a spell this way, that artifact enters tapped" (CR 614.1d): the replacement effect about the spell cast by the
/// way (`GrantedWay::spell_replacement`), made as it is cast.
fn enters_tapped(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = true;
    }
}

/// The greatest mana value among artifacts you control (CR 202.3), 0 with none. Edgar is not an artifact itself.
fn greatest_mana_value_among_artifacts_you_control(q: &dyn Query, player: PlayerId) -> i32 {
    q.permanents_of(player)
        .into_iter()
        .filter(|&id| q.chars(id).is(CardType::Artifact))
        .map(|id| q.mana_value(id) as i32)
        .max()
        .unwrap_or(0)
}

/// "Tools — Whenever Edgar attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control"
/// (CR 608.2h): X is counted on resolution.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_mana_value_among_artifacts_you_control(g, item.controller);
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        grow,
        "Tools \u{2014} Whenever Edgar attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control.",
    )],
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may cast an artifact spell from your graveyard.",
        cost: cast_an_artifact_once_each_turn,
        permission: true,
        spell_replacement: Some(0),
        ..GrantedWay::CAST
    }],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        next_creature_counter::spell_enters,
        enters_tapped,
        "enters tapped",
    )
    .text("If you cast a spell this way, that artifact enters tapped.")],
    ..oracle::EDGAR_MASTER_MACHINIST
};
