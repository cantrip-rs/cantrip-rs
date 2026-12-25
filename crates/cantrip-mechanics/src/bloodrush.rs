//! Bloodrush (an ability word, CR 207.2c): "Bloodrush — [cost], Discard this card: Target attacking creature gets +X/+Y [and
//! gains a keyword] until end of turn." Ghor-Clan Rampager, Pyrewild Shaman, Rubblebelt Maaka, Rubblehulk, Scab-Clan Charger,
//! Scorchwalker, Skarrg Goliath, Skinbrand Goblin, Slaughterhorn, Viashino Shanktail, Wasteland Viper, Wrecking Ogre and Zhur-Taa
//! Swine print it.
//!
//! It is an activated ability of the card in its owner's hand (CR 602.1a, 113.6m), never a spell, at instant speed. Its target is
//! any attacking creature, an opponent's as well (CR 115.1), so it can be activated only while a creature attacks; a creature
//! removed from combat before it resolves is no longer a legal target (CR 506.4, 608.2b). Once applied the effect lasts until end
//! of turn, whatever becomes of the combat (CR 611.2a).
//!
//! A card with bloodrush lists `ability(cost, effect, text)` among its `abilities`; `effect` is what the attacking creature, the
//! ability's first target, gets, and `text` the ability's full text.

use crate::targets;
use cantrip_api::*;

/// The bloodrush ability: `cost` and discarding the card, activated from the hand, targeting one attacking creature.
pub const fn ability(cost: ManaCost, effect: Effect, text: &'static str) -> AbilityDef {
    cantrip_api::ability(Cost::mana(cost).and(DISCARD_THIS), effect, text)
        .from(ZoneKind::Hand)
        .targets(&[targets::ATTACKING_CREATURE])
}
