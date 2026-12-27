use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers};
use cantrip_oracle as oracle;

/// "Pay {E}{E}: Prevent all damage that would be dealt to you this turn by a source of your choice." (CR 609.7a, 615.1, 611.2a):
/// the source is chosen as the ability resolves, and the prevention is about damage dealt to its controller, not to a target.
fn prevent_all_damage_from_a_source_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? else { return Ok(()) };
    let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::Player(item.controller), shield: Shield::All };
    g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    Ok(())
}

/// "When this enchantment enters, you get {E}{E}{E}{E} (four energy counters)." (CR 603.6a, 107.14).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::you_get_energy::<4>,
            "When this enchantment enters, you get {E}{E}{E}{E} (four energy counters).",
        ),
        ability(
            Cost::pay_energy(2),
            prevent_all_damage_from_a_source_to_you,
            "Pay {E}{E}: Prevent all damage that would be dealt to you this turn by a source of your choice.",
        ),
    ],
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE
        .text("Prevent all damage that would be dealt to you this turn by a source of your choice.")],
    ..oracle::CONSULATE_SURVEILLANCE
};
