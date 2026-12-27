//! Typecycling [cost] (CR 702.29e): "[Type]cycling [cost]" means "[Cost], Discard this card: Search your library for a
//! [type] card, reveal it, put it into your hand. Then shuffle." Eagles of the North (Plainscycling), Generous Ent
//! (Forestcycling), L\u{f3}rien Revealed (Islandcycling), Oliphaunt (Mountaincycling), Troll of Khazad-d\u{fb}m
//! (Swampcycling), Hobbit Hole (Halflingcycling), Homing Sliver (Slivercycling) and Vedalken Aethermage (Wizardcycling) print it. Plain cycling (CR 702.29a) is `triggers::cycling`; basic landcycling, whose type is the
//! basic supertype, is `basic_landcycling`, and artifact landcycling, whose type is two card types, is `artifact_landcycling`.
//!
//! A card with typecycling lists `ability(subtype, cost, text)` among its `abilities`; `subtype` is the basic land type
//! (or, for Halflingcycling, Slivercycling and Wizardcycling, the creature type) it searches for, a word of the text of the
//! card discarded (CR 612.2).

use crate::search_library;
use cantrip_api::*;

macro_rules! search_for {
    ($name:ident, $subtype:expr) => {
        fn $name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
            let player = item.controller;
            let wanted = g.words(item.object).subtype($subtype);
            let found = search_library(g, player, player, item.object, SearchDestination::Hand, 1, true, |q, c| q.chars(c).has_subtype(wanted))?;
            g.reveal(player, &found);
            let moves: Vec<(ObjectId, Zone)> = found.iter().map(|&c| (c, Zone::hand(player))).collect();
            g.move_together_revealed(&moves, MoveReason::Search);
            g.shuffle(player);
            Ok(())
        }
    };
}

search_for!(search_plains, Subtype::Plains);
search_for!(search_island, Subtype::Island);
search_for!(search_swamp, Subtype::Swamp);
search_for!(search_mountain, Subtype::Mountain);
search_for!(search_forest, Subtype::Forest);
search_for!(search_halfling, Subtype::Halfling);
search_for!(search_sliver, Subtype::Sliver);
search_for!(search_wizard, Subtype::Wizard);

/// The typecycling ability for a basic land type, Halfling, Sliver or Wizard, from the hand. `text` is the ability's full text, which a scenario's
/// `Ability:` matches.
pub const fn ability(subtype: Subtype, mana: ManaCost, text: &'static str) -> AbilityDef {
    let effect = match subtype {
        Subtype::Plains => search_plains,
        Subtype::Island => search_island,
        Subtype::Swamp => search_swamp,
        Subtype::Mountain => search_mountain,
        Subtype::Forest => search_forest,
        Subtype::Halfling => search_halfling,
        Subtype::Sliver => search_sliver,
        Subtype::Wizard => search_wizard,
        _ => panic!("typecycling is implemented for the basic land types, Halfling, Sliver and Wizard"),
    };
    cantrip_api::ability(crate::cycling::cost(mana), effect, text)
        .from(ZoneKind::Hand)
        .cycling()
}

/// Basic landcycling (CR 702.29e): "Search your library for a basic land card, reveal it, put it into your hand, then
/// shuffle." The basic supertype, not a basic land type, is what it looks for (CR 205.4c): Wastes qualifies and a
/// nonbasic Forest does not.
fn search_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::library::search_to_hand(g, item.controller, item.object,
        crate::library::Find::ONE.revealed(), crate::lands::is_basic_land_card)?;
    Ok(())
}

/// The basic landcycling ability, from the hand (CR 702.29e). Apex Witchstalker, Awaken the Inferno, Hexhaven Battalion,
/// Undulating Witness and Vinelasher Adept print it.
pub const fn basic_landcycling(mana: ManaCost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(crate::cycling::cost(mana), search_basic_land, text).from(ZoneKind::Hand).cycling()
}

/// Artifact landcycling (CR 702.29e): "Search your library for an artifact land card, reveal it, put it into your hand, then
/// shuffle": a card that is both an artifact and a land (CR 205.2b).
fn search_artifact_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifact_land = |q: &dyn Query, card: ObjectId| {
        let chars = q.chars(card);
        chars.is(CardType::Artifact) && chars.is(CardType::Land)
    };
    crate::library::search_to_hand(g, item.controller, item.object, crate::library::Find::ONE.revealed(), artifact_land)?;
    Ok(())
}

/// The artifact landcycling ability, from the hand (CR 702.29e). Sojourner's Companion prints it.
pub const fn artifact_landcycling(mana: ManaCost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(crate::cycling::cost(mana), search_artifact_land, text).from(ZoneKind::Hand).cycling()
}
