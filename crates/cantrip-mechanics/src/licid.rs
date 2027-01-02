//! The Licids' ability: "[Cost], {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it
//! to target creature. You may pay [cost] to end this effect." One continuous effect with no other end than the payment, a special
//! action (CR 116.2c, 611.2a). While it lasts the permanent is an Aura and no creature (its rulings: "stops being all other
//! permanent types"), and what the card says of "enchanted creature" does something; when it ends the permanent is the creature it
//! was, unattached by the state-based actions and still on the battlefield (CR 704.5p).

use crate::targets;
use cantrip_api::*;

/// The Licids' activated ability, for `mana` and {T}. The card lists `pay_to_end` first in its `delayed` abilities, and `CREATURE`
/// (`targets`) as its `becomes_aura_enchant`.
pub const fn become_an_aura(mana: Cost, text: &'static str) -> AbilityDef {
    ability(mana.and(TAP), become_an_aura_attached_to_the_target, text).targets(&[targets::CREATURE])
}

/// "You may pay [cost] to end this effect" (CR 116.2c): what the one whose effect it is may do any time they have priority. Paying is all it
/// does itself; `EffectKind::PayToEnd` ends the effect.
pub const fn pay_to_end(cost: Cost, text: &'static str) -> AbilityDef {
    ability(cost, no_effect, text).special_action()
}

/// The effect's parts are made in one instruction, so they are one effect (CR 611.2, 613.6), which the payment ends whole: the
/// ability is lost, every instance of it (CR 113.10b); it is an enchantment and nothing else, with Aura its only enchantment type (CR
/// 205.1a, 613.1d), and has enchant creature (CR 613.1f). It is still the permanent it was, so it keeps its color, its counters and
/// whether it is tapped. No part of it begins for a Licid that has left the battlefield (CR 400.7, `Game::add_effect`). One that
/// can't be attached to the creature - its own target (CR 303.4d), or one it can't enchant (CR 701.3b) - is an Aura all the same, and
/// unattached goes to the graveyard (CR 704.5m).
fn become_an_aura_attached_to_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let licid = item.object;
    let card = item.ability.card;
    instruction(g, |g| {
        for part in [
            EffectKind::SetTypes(TypeSet::of(&[CardType::Enchantment])),
            EffectKind::LoseSubtypesOf(CardType::Enchantment),
            EffectKind::AddSubtype(Subtype::Aura),
            EffectKind::LoseAbility(item.ability),
            EffectKind::Enchant(card),
            EffectKind::PayToEnd(AbilityRef::delayed(card, 0)),
        ] {
            g.add_effect(licid, licid, part, Duration::Indefinite);
        }
    });
    g.end_sentence();
    if let Some(creature) = g.state().target(item, 0).object() {
        g.attach(licid, creature);
    }
    Ok(())
}
