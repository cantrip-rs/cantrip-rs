use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target permanent you control gains protection from instant spells and from sorcery spells until end of turn" (CR 702.16,
/// 611.2a): the target gets protection from spells that are instants or sorceries, so those spells cannot target it and their
/// damage to it is prevented. An ability of an instant or sorcery card is no spell (CR 112.1) and is not stopped.
fn gains_protection_from_instants_and_sorceries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, target, EffectKind::ProtectionFromSpellTypes(TypeSet::of(&[CardType::Instant, CardType::Sorcery])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP),
        gains_protection_from_instants_and_sorceries,
        "{W}, {T}: Target permanent you control gains protection from instant spells and from sorcery spells until end of turn.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL])],
    ..oracle::DEVOTED_CARETAKER
};
