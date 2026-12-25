use cantrip_api::*;
use cantrip_mechanics::{bushido, prevention, replacements};
use cantrip_oracle as oracle;

/// "The next time a source of your choice would deal damage this turn, that damage is dealt to Opal-Eye instead" (CR 609.7a,
/// 614.9): whoever and however many it was to be dealt to, all of the one event. The source is chosen as the ability resolves.
/// Once Opal-Eye has left or is no creature, the damage stays where it was.
fn guard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? else { return Ok(()) };
    let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::Object(item.object), value: 0 };
    g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        ability(TAP, guard, "{T}: The next time a source of your choice would deal damage this turn, that damage is dealt to Opal-Eye instead."),
        ability(cost("{1}{W}"), prevention::next_1_damage_to_this_this_turn, "{1}{W}: Prevent the next 1 damage that would be dealt to Opal-Eye this turn."),
    ],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, replacements::damage_from_chosen_source, replacements::dealt_to_the_named_creature_instead,
        "that damage is dealt to Opal-Eye instead")
        .once()
        .text("The next time a source of your choice would deal damage this turn, that damage is dealt to Opal-Eye instead.")],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to Opal-Eye this turn.")],
    ..oracle::OPAL_EYE_KONDAS_YOJIMBO
};
