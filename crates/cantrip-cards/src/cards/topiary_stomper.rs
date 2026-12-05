use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{lands, lands_you_control};
use cantrip_oracle as oracle;

/// "When this creature enters, search your library for a basic land card, put it onto the battlefield tapped, then
/// shuffle." (CR 701.23, 701.24): the player may find none (CR 701.23b).
fn fetch_a_basic_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

/// "You control seven or more lands": the lands on the battlefield this creature's controller controls as it is now, read
/// through the layers.
fn seven_lands(q: &dyn Query, this: ObjectId) -> bool {
    lands_you_control(q, q.controller(this)) >= 7
}

/// "This creature can't attack ... unless you control seven or more lands" (CR 508.1c): asked of this creature as attackers
/// are declared. Once declared it stays attacking whatever happens to the lands (CR 506.4a).
fn attacks_only_with_seven_lands(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || seven_lands(q, attacker)
}

/// "This creature can't ... block unless you control seven or more lands" (CR 509.1b).
fn blocks_only_with_seven_lands(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    source != blocker || seven_lands(q, blocker)
}

pub static CARD: CardDef = CardDef {
    // Vigilance is a core keyword.
    abilities: &[triggered(
        THIS_ENTERS,
        fetch_a_basic_tapped,
        "When this creature enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    attack_rules: &[attacks_only_with_seven_lands],
    block_rules: &[blocks_only_with_seven_lands],
    ..oracle::TOPIARY_STOMPER
};
