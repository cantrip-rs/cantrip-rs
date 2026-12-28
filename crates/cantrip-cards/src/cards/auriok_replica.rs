use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent all damage a source of your choice would deal to you this turn" (CR 609.7a, 615.1): the source is chosen as the ability
/// resolves, and the prevention is about its damage to the ability's controller alone.
fn prevent_all_damage_from_a_source_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? else { return Ok(()) };
    let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::Player(item.controller), shield: Shield::All };
    g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(SACRIFICE_THIS),
        prevent_all_damage_from_a_source_to_you,
        "{W}, Sacrifice this creature: Prevent all damage a source of your choice would deal to you this turn.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all damage a source of your choice would deal to you this turn.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::AURIOK_REPLICA
};
