//! Amass [subtype] N (CR 701.47a): "Put N +1/+1 counters on an Army you control. If you don't control an Army, create a
//! 0/0 black [subtype] Army creature token first. The Army becomes a [subtype] in addition to its other types."
//! Orcish Bowmasters and Sauron, the Dark Lord amass Orcs 1.

use crate::choose;
use cantrip_api::*;

/// Amass `subtype` `n`: `controller` amasses, creating `token`, the 0/0 black `subtype` Army creature token, when they have no
/// Army, and putting the counters on their Army themselves (CR 122.6), though another player's effect has them amass.
/// `subtype` is the word the card prints, read through `source`'s text (CR 612.2): the rest of the Army is the keyword
/// action's own (CR 701.47a), which no text change reaches.
pub fn amass(
    g: &mut dyn Game,
    controller: PlayerId,
    source: ObjectId,
    token: &'static CardDef,
    subtype: Subtype,
    n: i32,
) -> Result<(), Suspend> {
    amass_army(g, controller, source, token, subtype, n).map(|_| ())
}

/// `amass`, and the Army the player chose to receive the counters, "the amassed Army" (CR 701.47c): whether or not it received
/// counters. `None` if there was none to choose. Goblin Plate Mail attaches itself to it; Foray of Orcs, Grishnakh, Brash Instigator
/// and Surrounded by Orcs read its power.
pub fn amass_army(
    g: &mut dyn Game,
    controller: PlayerId,
    source: ObjectId,
    token: &'static CardDef,
    subtype: Subtype,
    n: i32,
) -> Result<Option<ObjectId>, Suspend> {
    let armies = |g: &dyn Game| -> Vec<ObjectId> {
        g.permanents_of(controller)
            .into_iter()
            .filter(|&id| {
                let c = g.chars(id);
                c.is(CardType::Creature) && c.has_subtype(Subtype::Army)
            })
            .collect()
    };
    let printed = subtype;
    let subtype = g.words(source).subtype(printed);
    let mut candidates = armies(g);
    if candidates.is_empty() {
        let token = g.card_id(token);
        let words = Words::NONE.changed(Word::Subtype(printed), Word::Subtype(subtype));
        g.create_tokens_worded(&[(token, controller)], false, None, words)?;
        candidates = armies(g);
    }
    let army = match candidates.as_slice() {
        [only] => *only,
        // Several Armies: which gets the counters is chosen, not targeted (CR 701.47a). "Army" is amass's own word, not the
        // amassing card's: a text change to that card leaves it (`Selection::by_rule`).
        _ => match choose::select(g, controller, source, Purpose::PutCounters(CounterKind::PlusOne, n.clamp(0, 255) as u8), candidates.clone(), Selection::listed(Count::Exactly(1), &candidates, candidates.clone()).called("Army").by_rule())?.first() {
            Some(&army) => army,
            None => return Ok(None),
        },
    };
    // The amassing player puts them (CR 701.47a, 122.6), whoever controls the effect: Azog's "its controller amasses".
    g.add_counters_by(controller, army, CounterKind::PlusOne, n);
    if !g.chars(army).has_subtype(subtype) {
        g.add_effect(source, army, EffectKind::AddSubtype(subtype), Duration::Indefinite);
    }
    Ok(Some(army))
}

/// "Amass Goblins N" as a whole ability or spell effect: the Goblin Army token is `tokens::GOBLIN_ARMY` (CR 701.47a).
/// Down, Down to Goblin-town, Bothersome Noisemaker, Goblin-town Flunkies and Misty Mountains Raider print it with
/// their own `N`.
pub fn amass_goblins<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass(g, item.controller, item.object, &crate::tokens::GOBLIN_ARMY, Subtype::Goblin, N)
}

/// "Amass Zombies N" as a whole ability or spell effect: the Zombie Army token is `tokens::ZOMBIE_ARMY` (CR 701.47a). "Zombies"
/// is the printed word, which `amass` reads through the card's text (CR 612.2). Herald of the Dreadhorde and Relentless Advance
/// print it with 2 and 3; Dreadhorde Invasion with 1.
pub fn amass_zombies<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass(g, item.controller, item.object, &crate::tokens::ZOMBIE_ARMY, Subtype::Zombie, N)
}

/// "Amass Orcs N. When you do, ..." (CR 701.47b, 603.12): `card`'s first `delayed` ability triggers whatever the amassing managed,
/// about "the amassed Army" (CR 701.47c), its subject, whose power it reads as it is, or last was, when it needs it (CR 608.2h).
/// Foray of Orcs and Grishnákh, Brash Instigator print it with 2.
pub fn amass_orcs_and_when_you_do<const N: i32>(g: &mut dyn Game, item: &StackItem, card: &'static CardDef) -> Result<(), Suspend> {
    let army = amass_army(g, item.controller, item.object, &crate::tokens::ORC_ARMY, Subtype::Orc, N)?;
    let card = g.card_id(card);
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(card, 0), army.map_or(Target::None, Target::Object));
    Ok(())
}

/// "Amass Orcs N" as a whole ability or spell effect: the Orc Army token is `tokens::ORC_ARMY` (CR 701.47a). Sauron, the Dark
/// Lord prints it with 1; Dunland Crebain and Warg Rider with 2.
pub fn amass_orcs<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass(g, item.controller, item.object, &crate::tokens::ORC_ARMY, Subtype::Orc, N)
}

/// "Amass Slivers N" as a whole ability or spell effect: the Sliver Army token is `tokens::SLIVER_ARMY` (CR 701.47a). Lazotep
/// Sliver prints it with 2.
pub fn amass_slivers<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass(g, item.controller, item.object, &crate::tokens::SLIVER_ARMY, Subtype::Sliver, N)
}
