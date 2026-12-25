use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dies, if an Aura you controlled was attached to it" (CR 700.4, 603.4, 603.10a): any player's creature, looked
/// back on, so `q` is the game as it was just before the creature died - Dawn Evangel's own death and an Aura that left together
/// with the creature included, an Aura that had left it earlier not. Once for the creature, however many Auras it had; who
/// enchanted it is what counts, so an Aura an opponent controlled does not. What was so then cannot change before the ability resolves.
fn a_creature_with_an_aura_you_controlled_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old: creature, .. } = event else { return None };
    let fired = triggers::creature_dies(q, me.source, event)?;
    let enchanted = q
        .permanents_of(me.controller)
        .into_iter()
        .any(|aura| q.attached_to(aura) == Some(*creature) && q.chars(aura).has_subtype(Subtype::Aura));
    enchanted.then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_creature_with_an_aura_you_controlled_dies),
        effects::return_first_target_to_hand,
        "Whenever a creature dies, if an Aura you controlled was attached to it, return target creature card with mana value 2 or less from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::DAWN_EVANGEL
};
