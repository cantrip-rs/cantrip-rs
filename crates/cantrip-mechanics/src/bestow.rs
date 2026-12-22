//! Bestow [cost] (CR 702.103): "If you cast this card for its bestow cost, it's an Aura enchantment spell with enchant
//! creature. It becomes a creature again if it becomes unattached." Detective's Phoenix and Springheart Nantuko print it.
//!
//! The bestow field of the card (`bestow: Some(&BESTOWED)`) is the core's. A card with bestow builds `BESTOWED` with
//! `bestowed` from its oracle characteristics, adding what it says of casting it that way (an `additional_cost`) and nothing else: its
//! other abilities are the card's, which the bestowed spell and permanent still are (`CardTable::current`).
//! The bestow cost is the card's `bestow_cost`; the bestowed spell keeps the card's mana cost (CR 702.103b, 202.3).

use crate::targets;
use cantrip_api::*;

/// What `card` is cast as bestowed (CR 702.103b, 205.1a): an Aura enchantment with "enchant creature", not a creature. Bestow's effects
/// in the layers read its card types, subtypes and enchant ability off it.
pub const fn bestowed(card: CardDef) -> CardDef {
    CardDef {
        types: TypeSet::of(&[CardType::Enchantment]),
        subtypes: SubtypeSet::of(&[Subtype::Aura]),
        power: None,
        toughness: None,
        enchant: Some(targets::CREATURE),
        ..card
    }
}

/// "This creature and enchanted creature each get ..." (CR 604.1): the `StaticDef::affects` of a bestow card whose effect reaches
/// both the card itself (`statics::itself`) and the creature it is attached to (`attach::attached_object`). A bestowed Aura is not a
/// creature and has no power or toughness for the effect to change. Nighthowler and Eidolon of Countless Battles print it.
pub fn itself_or_enchanted_creature(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    crate::statics::itself(view, source, affected, so_far) || crate::attach::attached_object(view, source, affected, so_far)
}

/// "Whenever this creature or enchanted creature attacks" (CR 508.1m, 603.2): one trigger for either creature, judged on the
/// attack declaration. The attacking creature is the trigger's subject, from which "defending player" (CR 508.5) is read. Heliod's
/// Emissary and Spiteful Returned print it. The `listens` mask is `EventMask::ATTACKS`, as for `triggers::THIS_ATTACKS`.
pub fn this_or_enchanted_creature_attacks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if *attacker == source || q.attached_to(source) == Some(*attacker) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "This creature gets +P/+T until end of turn. If this permanent is an Aura, enchanted creature gets +P/+T until end of turn
/// instead" (CR 611.2a, 608.2c): the effect of an activated ability. Which it is, is judged as the ability resolves (the ruling on
/// Everflame Eidolon): an Aura then, the creature it enchants gets the bonus; a creature by then (CR 702.103f), it gets it itself. A card
/// with bestow is an Aura exactly while it is attached, so that is what is read. Erebos's Emissary and Everflame Eidolon print it.
pub fn pump_this_or_enchanted<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    let pumped = g.obj(me).attached_to.unwrap_or(me);
    crate::pump(g, me, pumped, P, T);
    Ok(())
}
